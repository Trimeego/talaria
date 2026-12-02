use serde_json::Value;

/// A JSON-RPC error answered by the gateway.
#[derive(Debug, Clone, thiserror::Error)]
#[error("rpc error {code}: {message}")]
pub struct RpcError {
    pub code: i64,
    pub message: String,
    pub data: Option<Value>,
}

impl RpcError {
    /// The structured `reason` the gateway attaches to refusals, if any.
    pub fn reason(&self) -> Option<&str> {
        self.data.as_ref()?.get("reason")?.as_str()
    }
}

/// JSON-RPC and gateway error codes Talaria acts on.
pub mod code {
    pub const METHOD_NOT_FOUND: i64 = -32601;
    pub const INTERNAL: i64 = -32603;
    /// Unknown parameter keys or invalid params.
    pub const INVALID_PARAMS_LEGACY: i64 = 4000;
    pub const INVALID_PARAMS: i64 = 4001;
    /// "No window here shows this session"; counts as a decline only when the gateway says so.
    pub const SESSION_NOT_SHOWN: i64 = 4404;
}

#[derive(Debug, thiserror::Error)]
pub enum GatewayError {
    #[error(transparent)]
    Rpc(#[from] RpcError),
    #[error("connection closed")]
    Closed,
    #[error("request timed out: {0}")]
    Timeout(String),
    #[error("malformed response for {method}: {detail}")]
    Malformed { method: String, detail: String },
    #[error("attach failed: {0}")]
    Attach(#[from] crate::attach::AttachError),
    #[error("transport: {0}")]
    Transport(String),
    #[error("handshake: {0}")]
    Handshake(String),
    #[error("Hermes is missing required capabilities {missing:?}; upgrade Hermes")]
    MissingCapabilities { missing: Vec<String> },
}
