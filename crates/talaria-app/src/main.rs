//! Talaria: wires the gateway supervisor (tokio, on its own threads) to the gpui window.

mod backend;
mod demo;

use gpui::{App, AppContext, Application};
use talaria_ui::{open_main_window, Model};
use tokio::sync::mpsc::unbounded_channel;

fn main() {
    // `talaria status ...` is a command-line client of the running app, not a second app.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(code) = talaria_status::cli::run(&args) {
        std::process::exit(i32::from(code));
    }
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    let (actions_tx, actions_rx) = unbounded_channel();
    let (ui_tx, mut ui_rx) = unbounded_channel::<backend::UiUpdate>();
    let _guard = rt.enter();
    let status = std::sync::Arc::new(talaria_status::Hub::new());
    {
        let hub = status.clone();
        rt.spawn(async move {
            if let Err(e) = talaria_status::serve(hub, &talaria_status::default_socket_path()).await
            {
                eprintln!("status socket: {e}");
            }
        });
    }
    if std::env::var_os("TALARIA_DEMO").is_some() {
        // Canned sessions, no gateway: for looking at the interface.
        demo::run(ui_tx);
        rt.spawn(async move {
            let mut rx = actions_rx;
            while rx.recv().await.is_some() {}
        });
    } else {
        rt.spawn(backend::run(actions_rx, ui_tx));
    }

    Application::new().run(move |cx: &mut App| {
        talaria_ui::init(cx);
        let model = cx.new(|_| Model::new(actions_tx));
        open_main_window(cx, model.clone());
        cx.spawn(async move |cx| {
            while let Some(update) = ui_rx.recv().await {
                let done = model.update(cx, |m, cx| match update {
                    backend::UiUpdate::State { profile, apply } => {
                        m.update_profile(&profile, cx, apply);
                        if let Some(s) = m.profile_state(&profile) {
                            let items: Vec<_> = s
                                .status_items()
                                .into_iter()
                                .map(|(session_id, title, a)| talaria_status::Item {
                                    session_id,
                                    title,
                                    state: a.into(),
                                })
                                .collect();
                            status.publish(&profile, &items);
                        }
                    }
                    backend::UiUpdate::Profiles(list) => m.set_profiles(list, cx),
                    backend::UiUpdate::Show(name) => m.switch_profile(&name, cx),
                });
                if done.is_err() {
                    break; // the app is closing
                }
            }
        })
        .detach();
    });
}
