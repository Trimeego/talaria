use serde_json::json;
use talaria_protocol::methods::{self as m, Event, Method, ServerRequest};

fn canonical<M: Method>() -> bool {
    M::CANONICAL
}

#[test]
fn m1_methods_use_canonical_shapes() {
    assert!(canonical::<m::PromptSubmit>());
    assert!(canonical::<m::PromptReceipt>());
    assert!(canonical::<m::SessionList>());
    assert!(canonical::<m::SessionResume>());
    assert!(canonical::<m::SessionEventsSince>());
    assert!(canonical::<m::SessionMutate>());
    assert!(canonical::<m::ApprovalRespond>());
    assert!(canonical::<m::ClarifyRespond>());
    assert!(canonical::<m::RuntimeDescribe>());
}

#[test]
fn legacy_only_methods_are_marked() {
    assert!(!canonical::<m::ClientCapabilities>());
    assert_eq!(
        <m::ClientCapabilities as Method>::NAME,
        "client.capabilities"
    );
}

#[test]
fn catalog_sizes_match_contract() {
    assert_eq!(m::SERVER_REQUESTS.len(), 16);
    assert_eq!(m::EVENTS.len(), 80);
    assert!(m::SERVER_REQUESTS.contains(&"approval"));
    assert!(m::EVENTS.contains(&"message.delta"));
    assert_eq!(<m::SrqApproval as ServerRequest>::NAME, "approval");
    assert_eq!(<m::EvMessageDelta as Event>::NAME, "message.delta");
}

#[test]
fn results_tolerate_unknown_fields() {
    // A newer Hermes may add fields; incoming types must not reject them.
    let v = json!({ "kind": "trial", "profile": null, "added_in_a_future_release": 1 });
    let p: talaria_protocol::types::FreeTierClaimNudgeParams = serde_json::from_value(v).unwrap();
    assert_eq!(p.profile, None);
}

#[test]
fn outgoing_params_omit_unset_optionals() {
    // The gateway refuses unknown keys, so unset optionals must be absent, never null.
    let p = talaria_protocol::types::FreeTierClaimNudgeParams::default();
    let v = serde_json::to_value(&p).unwrap();
    assert!(v.get("profile").is_none(), "{v}");
}

#[test]
fn default_false_flags_are_not_sent() {
    // `queued`, `finite`, `voice_turn` and friends default to false on the gateway; omitting them
    // keeps requests minimal.
    let p: talaria_protocol::types::CanonicalSubmitParams =
        serde_json::from_value(json!({ "session_id": "s", "text": "t", "input_id": "i" })).unwrap();
    let v = serde_json::to_value(&p).unwrap();
    assert_eq!(
        v,
        json!({ "session_id": "s", "text": "t", "input_id": "i" })
    );
}
