//! Real frames captured from a Hermes v0.23.5 gateway (redacted) must parse into the generated types.
use serde::de::DeserializeOwned;
use serde_json::Value;
use talaria_protocol::methods::{self as m, Event, Method};

fn fixture() -> Vec<Value> {
    let p = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../talaria-gateway/tests/fixtures/handshake.v0.23.5.json"
    );
    let v: Vec<Value> = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
    v.into_iter().map(|f| f["frame"].clone()).collect()
}

fn result_of<T: DeserializeOwned>(id: i64) -> T {
    let f = fixture()
        .into_iter()
        .find(|f| f["id"] == id && f.get("result").is_some())
        .expect("reply frame");
    serde_json::from_value(f["result"].clone()).unwrap_or_else(|e| panic!("id {id}: {e}"))
}

fn id_of<M: Method>() -> i64 {
    match M::NAME {
        "client.capabilities" => 1,
        "runtime.describe" => 2,
        "session.list" => 3,
        n => panic!("no fixture for {n}"),
    }
}

fn parse_result<M: Method>() -> M::Result
where
    M::Result: DeserializeOwned,
{
    result_of(id_of::<M>())
}

#[test]
fn gateway_ready_event_parses() {
    let f = &fixture()[0];
    assert_eq!(f["params"]["type"], <m::EvGatewayReady as Event>::NAME);
    let _: <m::EvGatewayReady as Event>::Payload =
        serde_json::from_value(f["params"]["payload"].clone()).unwrap();
}

#[test]
fn client_capabilities_result_parses() {
    let _ = parse_result::<m::ClientCapabilities>();
}

#[test]
fn runtime_describe_result_parses() {
    let _ = parse_result::<m::RuntimeDescribe>();
}

#[test]
fn session_list_result_parses() {
    let _ = parse_result::<m::SessionList>();
}
