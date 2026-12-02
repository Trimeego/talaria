//! Produces a connected [`Transport`]. The supervisor re-asks for a fresh one on every reconnect,
//! because a ticket is single use.

use std::future::Future;

use crate::{
    attach::{AttachMode, Attacher},
    error::GatewayError,
    transport::{dial_ws, Transport},
};

pub trait Connector: Send + Sync + 'static {
    fn connect(
        &self,
        mode: AttachMode,
    ) -> impl Future<Output = Result<Transport, GatewayError>> + Send;
}

/// Attach (local or over SSH), then dial the WebSocket it names.
pub struct WsConnector<A: Attacher> {
    pub attacher: A,
}

impl<A: Attacher> Connector for WsConnector<A> {
    async fn connect(&self, mode: AttachMode) -> Result<Transport, GatewayError> {
        let info = self.attacher.attach(mode).await?;
        dial_ws(&info).await
    }
}
