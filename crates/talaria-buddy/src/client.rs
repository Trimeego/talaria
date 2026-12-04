//! The device's HTTP API, as far as Talaria uses it. Plain HTTP on the local network, one short
//! connection per request, no redirects.

use std::{net::SocketAddr, sync::Mutex, time::Duration};

use http_body_util::{BodyExt, Full, Limited};
use hyper::{body::Bytes, Request};
use hyper_util::rt::TokioIo;
use serde_json::{json, Value};
use talaria_core::buddy::Character;
use tokio::net::TcpStream;

/// Replies usually take under 50 ms, and can take 3 s.
const LIMIT: Duration = Duration::from_secs(5);
const MAX_BODY: usize = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// No answer: off, away, or macOS does not let Talaria reach the local network.
    Unreachable,
    /// It answered, and not as an ESP Buddy would.
    NotABuddy,
    Status(u16),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Unreachable => f.write_str(
                "No answer. Check that it is on and on this network, and that Talaria is allowed in \
                 System Settings → Privacy & Security → Local Network.",
            ),
            Error::NotABuddy => f.write_str("Something answered, but it is not an ESP Buddy."),
            Error::Status(s) => write!(f, "The buddy refused the request ({s})."),
        }
    }
}

pub struct Client {
    /// `host[:port]`, sent as `Host` exactly as registered: the device refuses other names.
    authority: String,
    /// Where it was last found: looking up a `.local` name can take seconds.
    addr: Mutex<Option<SocketAddr>>,
}

impl Client {
    /// `url` as `talaria_core::buddy::valid_url` returns it.
    pub fn new(url: &str) -> Self {
        Client {
            authority: url.trim_start_matches("http://").to_owned(),
            addr: Mutex::new(None),
        }
    }

    /// Checks that this is an ESP Buddy, and lists its characters.
    pub async fn characters(&self) -> Result<Vec<Character>, Error> {
        let info = self.json("GET", "/api/info", None).await?;
        if info["api"].as_u64().is_none() || info["firmware"].as_str().is_none() {
            return Err(Error::NotABuddy);
        }
        let v = self.json("GET", "/api/characters", None).await?;
        let list: Vec<Character> = v["characters"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| {
                Character::new(c["id"].as_str()?, c["name"].as_str()?, c["etag"].as_str())
            })
            .collect();
        if list.is_empty() {
            return Err(Error::NotABuddy);
        }
        Ok(list)
    }

    pub async fn express(&self, message: &Value) -> Result<(), Error> {
        self.json("POST", "/api/express", Some(message))
            .await
            .map(drop)
    }

    /// Whether another program that named itself has something other than neutral up.
    pub async fn busy_with_another(&self) -> Result<bool, Error> {
        let s = self.json("GET", "/api/state", None).await?;
        let caller = s["caller"].as_str().unwrap_or("");
        Ok(!caller.is_empty()
            && caller != "Talaria"
            && s["state"] != json!("neutral")
            && s["asleep"] != json!(true))
    }

    /// A character's picture, as PNG.
    pub async fn picture(&self, character: &str) -> Result<Vec<u8>, Error> {
        let path = format!("/api/characters/{character}/image");
        let b = self.request("GET", &path, None).await?;
        if b.starts_with(b"\x89PNG") {
            Ok(b.to_vec())
        } else {
            Err(Error::NotABuddy)
        }
    }

    async fn json(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, Error> {
        let b = self.request(method, path, body).await?;
        serde_json::from_slice(&b).map_err(|_| Error::NotABuddy)
    }

    async fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Bytes, Error> {
        match tokio::time::timeout(LIMIT, self.exchange(method, path, body)).await {
            Ok(Err(Error::Unreachable)) | Err(_) => {
                *self.addr.lock().unwrap() = None; // it may have moved
                Err(Error::Unreachable)
            }
            Ok(r) => r,
        }
    }

    async fn exchange(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Bytes, Error> {
        let gone = |_| Error::Unreachable;
        let known = *self.addr.lock().unwrap();
        let addr = match known {
            Some(a) => a,
            None => self.find().await?,
        };
        let stream = TcpStream::connect(addr).await.map_err(gone)?;
        let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .map_err(|_| Error::Unreachable)?;
        // Ends with this request, whatever happens to it.
        let conn = AbortOnDrop(tokio::spawn(async move {
            let _ = conn.await;
        }));
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", &self.authority)
            .header("connection", "close");
        if body.is_some() {
            req = req.header("content-type", "application/json");
        }
        let bytes = body.map(|b| Bytes::from(b.to_string())).unwrap_or_default();
        let req = req.body(Full::new(bytes)).map_err(|_| Error::Unreachable)?;
        let resp = sender
            .send_request(req)
            .await
            .map_err(|_| Error::Unreachable)?;
        let status = resp.status().as_u16();
        let out = Limited::new(resp.into_body(), MAX_BODY)
            .collect()
            .await
            .map_err(|_| Error::Unreachable)?
            .to_bytes();
        drop(conn);
        *self.addr.lock().unwrap() = Some(addr);
        if (200..300).contains(&status) {
            Ok(out)
        } else {
            Err(Error::Status(status))
        }
    }

    async fn find(&self) -> Result<SocketAddr, Error> {
        let host = if self.authority.contains(':') {
            self.authority.clone()
        } else {
            format!("{}:80", self.authority)
        };
        let found: Vec<SocketAddr> = tokio::net::lookup_host(host)
            .await
            .map_err(|_| Error::Unreachable)?
            .collect();
        // The device speaks IPv4.
        found
            .iter()
            .find(|a| a.is_ipv4())
            .or(found.first())
            .copied()
            .ok_or(Error::Unreachable)
    }
}

struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}
