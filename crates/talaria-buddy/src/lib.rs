//! ESP Buddy (ADR 0017). The buddy is an add-on: everything here runs in one background task that
//! nothing waits for, keeps only the newest face, and stays quiet when the device is missing.

mod client;

use std::{sync::Arc, time::Duration};

pub use client::{Client, Error};
use serde_json::json;
use talaria_core::buddy::{Config, Director, Frame, Link, Signal, RENEW};
use tokio::{sync::watch, time::Instant};

/// What the faces are made from, replaced whole on every change.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub config: Arc<Config>,
    pub signals: Vec<Signal>,
    /// The agent whose character was just picked, and a count so that picking again counts.
    pub introduce: Option<(String, u64)>,
    /// A face the user asked to see, and how long it takes (`View::trial`).
    pub trial: Option<(serde_json::Value, Duration, u64)>,
}

/// Faces change with time too (a finish passes), so a live scene is looked at this often.
const TICK: Duration = Duration::from_secs(1);
const FIRST_WAIT: Duration = Duration::from_secs(5);
const LONGEST_WAIT: Duration = Duration::from_secs(300);
/// Another program has the display: look again after this.
const POLITE: Duration = Duration::from_secs(30);

/// Shows faces until the scene's sender is dropped. `link` is told when the connection's state changes.
pub async fn run(mut scenes: watch::Receiver<Scene>, link: impl Fn(Link) + Send) {
    let mut director = Director::default();
    let mut client: Option<(String, Client)> = None;
    let mut told = Link::Off;
    let mut tell = |l: Link| {
        if l != told {
            told = l;
            link(l);
        }
    };
    let mut looks = Default::default();
    let mut introduced = None;
    let mut tried = scenes.borrow().trial.clone();
    // The last face the device took, and when.
    let mut shown: Option<(Frame, Instant)> = None;
    let mut wait = FIRST_WAIT;
    let mut not_before: Option<Instant> = None;
    loop {
        let scene = scenes.borrow_and_update().clone();
        let url = scene.config.url.clone().filter(|_| !scene.config.paused);
        let Some(url) = url else {
            // No buddy, or paused: let go of the display once, then do nothing at all.
            if let (Some((_, c)), Some((f, _))) = (&client, shown.take()) {
                if f.lasting {
                    let _ = let_go(c, &f).await;
                }
            }
            (client, not_before, wait) = (None, None, FIRST_WAIT);
            tell(Link::Off);
            if scenes.changed().await.is_err() {
                return;
            }
            continue;
        };
        if client.as_ref().is_none_or(|(u, _)| *u != url) {
            client = Some((url.clone(), Client::new(&url)));
            (shown, not_before, wait) = (None, None, FIRST_WAIT);
        }
        let now = Instant::now();
        if scene.introduce != introduced {
            introduced = scene.introduce.clone();
            if let Some((key, _)) = &introduced {
                director.introduce(key, now.into_std());
                not_before = None;
            }
        }
        if scene.trial != tried {
            tried = scene.trial.clone();
            if let Some((body, time, _)) = &tried {
                let ok = client.as_ref().expect("set above").1.express(body).await;
                if ok.is_ok() {
                    tell(Link::Connected);
                    // Then back to what the agents are doing.
                    (shown, not_before) = (None, Some(Instant::now() + *time));
                } else {
                    tell(Link::Unreachable);
                }
            }
        }
        if looks != scene.config.looks {
            looks = scene.config.looks.clone();
            shown = shown.map(|(f, _)| (f, now - RENEW)); // the same face may look different now
        }
        // Followed even while the device is away, so its return finds the right face.
        let frame = director.frame(&scene.signals, &looks, now.into_std());
        let live = frame.as_ref().is_some_and(|f| f.lasting);
        let due = match (&frame, &shown) {
            (Some(f), Some((was, at))) => {
                f.id != was.id || (f.lasting && now.duration_since(*at) >= RENEW)
            }
            (Some(_), None) => true,
            (None, Some((was, _))) => was.lasting,
            (None, None) => false,
        };
        if due && not_before.is_none_or(|t| now >= t) {
            let c = &client.as_ref().expect("set above").1;
            match send(c, frame.as_ref(), shown.as_ref(), now).await {
                Ok(true) => {
                    shown = frame.map(|f| (f, Instant::now()));
                    (wait, not_before) = (FIRST_WAIT, None);
                    tell(Link::Connected);
                }
                Ok(false) => not_before = Some(Instant::now() + POLITE),
                Err(_) => {
                    not_before = Some(Instant::now() + wait);
                    wait = (wait * 2).min(LONGEST_WAIT);
                    tell(Link::Unreachable);
                }
            }
        }
        let changed = if live || due {
            tokio::select! {
                r = scenes.changed() => r,
                () = tokio::time::sleep(TICK) => Ok(()),
            }
        } else {
            scenes.changed().await
        };
        if changed.is_err() {
            return;
        }
    }
}

/// Sends a face (or lets go of the display for None). False: another program is using it.
async fn send(
    c: &Client,
    frame: Option<&Frame>,
    shown: Option<&(Frame, Instant)>,
    now: Instant,
) -> Result<bool, Error> {
    let Some(f) = frame else {
        if let Some((was, _)) = shown {
            let_go(c, was).await?;
        }
        return Ok(true);
    };
    // Someone else may have come since the last face; only the urgent ones interrupt them.
    let recent = shown.is_some_and(|(_, at)| now.duration_since(*at) < POLITE);
    if !recent && !f.mood.interrupts_others() && c.busy_with_another().await? {
        return Ok(false);
    }
    let mut body = f.body.clone();
    // A renewal is the same face: its gesture was played.
    if shown.is_some_and(|(was, _)| was.id == f.id) {
        if let Some(o) = body.as_object_mut() {
            o.remove("gesture");
        }
    }
    c.express(&body).await?;
    Ok(true)
}

/// Ends Talaria's lasting face, unless another program has the display by now.
async fn let_go(c: &Client, was: &Frame) -> Result<(), Error> {
    if c.busy_with_another().await? {
        return Ok(());
    }
    c.express(
        &json!({ "state": "neutral", "character": was.body["character"], "caller": "Talaria" }),
    )
    .await
}
