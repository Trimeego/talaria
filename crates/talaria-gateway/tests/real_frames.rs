//! Frames captured from a real Hermes v0.23.5 gateway by `live_stub` (see that test). They pin our
//! parsing of prompts to what the gateway actually sends, not to what upstream's source suggests.

use serde_json::Value;
use talaria_gateway::{
    prompt::{PendingPrompt, PromptKind},
    rpc::EventFrame,
};

fn frame(name: &str) -> EventFrame {
    let path = format!(
        "{}/tests/fixtures/live/{name}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let v: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    EventFrame {
        kind: v["kind"].as_str().unwrap().into(),
        payload: v["payload"].clone(),
        session_id: Some("s".into()),
        seq: None,
        replay_epoch: None,
        authority_epoch: None,
        execution_generation: v["execution_generation"].as_i64(),
        admission_id: None,
    }
}

#[test]
fn a_real_approval_request_parses_with_its_four_choices() {
    let p = PendingPrompt::from_event(&frame("approval_request")).expect("approval parses");
    assert_eq!(p.kind, PromptKind::Approval);
    assert_eq!(p.choices, ["once", "deny", "session", "always"]);
    assert!(!p.prompt.prompt_id.is_empty());
    assert_eq!(p.prompt.execution_generation, 1);
}

#[test]
fn a_real_clarify_request_parses_with_its_choices() {
    let p = PendingPrompt::from_event(&frame("clarify_request")).expect("clarify parses");
    assert_eq!(p.kind, PromptKind::Clarify);
    assert_eq!(p.choices.len(), 2);
    assert_eq!(p.prompt.execution_generation, 1);
}
