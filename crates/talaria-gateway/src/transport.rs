//! Frame-level transport: a pair of channels carrying one JSON-RPC frame per message.
//! The WebSocket is one implementation; the fake gateway is another.

use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::{
    client::IntoClientRequest, http::HeaderValue, protocol::Message,
};

use crate::{attach::AttachInfo, error::GatewayError};

/// One end of a connection. When `rx` yields `None` the peer is gone.
pub struct Transport {
    pub tx: mpsc::UnboundedSender<String>,
    pub rx: mpsc::UnboundedReceiver<String>,
    /// The WebSocket URL dialed (no ticket in it), for the REST API on the same listener.
    pub url: Option<String>,
}

/// An in-memory connected pair.
pub fn duplex() -> (Transport, Transport) {
    let (a_tx, b_rx) = mpsc::unbounded_channel();
    let (b_tx, a_rx) = mpsc::unbounded_channel();
    (
        Transport {
            tx: a_tx,
            rx: a_rx,
            url: None,
        },
        Transport {
            tx: b_tx,
            rx: b_rx,
            url: None,
        },
    )
}

/// Dials the gateway WebSocket with the attach protocols.
///
/// The single-use ticket rides in the subprotocol list, so the request is never logged or formatted.
pub async fn dial_ws(info: &AttachInfo) -> Result<Transport, GatewayError> {
    let mut request = info
        .url()
        .into_client_request()
        .map_err(|e| GatewayError::Transport(format!("bad gateway url: {e}")))?;
    let protocols = HeaderValue::from_str(&info.protocols().join(", "))
        .map_err(|_| GatewayError::Transport("invalid websocket subprotocol".into()))?;
    request
        .headers_mut()
        .insert("Sec-WebSocket-Protocol", protocols);

    let (ws, _response) = tokio_tungstenite::connect_async(request)
        .await
        .map_err(|e| GatewayError::Transport(info.redact(&e.to_string())))?;
    let (mut sink, mut stream) = ws.split();

    let (to_app, app_rx) = mpsc::unbounded_channel::<String>();
    let (app_tx, mut from_app) = mpsc::unbounded_channel::<String>();

    tokio::spawn(async move {
        loop {
            tokio::select! {
                incoming = stream.next() => match incoming {
                    Some(Ok(Message::Text(t))) => { if to_app.send(t.to_string()).is_err() { break; } }
                    Some(Ok(Message::Binary(b))) => {
                        if let Ok(t) = String::from_utf8(b.to_vec()) {
                            if to_app.send(t).is_err() { break; }
                        }
                    }
                    Some(Ok(Message::Ping(p))) => { let _ = sink.send(Message::Pong(p)).await; }
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    Some(Ok(_)) => {}
                },
                outgoing = from_app.recv() => match outgoing {
                    Some(t) => { if sink.send(Message::text(t)).await.is_err() { break; } }
                    None => { let _ = sink.close().await; break; }
                },
            }
        }
        // Dropping `to_app` ends the app's rx, which is how the app learns the socket is gone.
    });

    Ok(Transport {
        tx: app_tx,
        rx: app_rx,
        url: Some(info.url().to_owned()),
    })
}
