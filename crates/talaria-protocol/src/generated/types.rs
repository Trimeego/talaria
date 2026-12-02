///`A2aForwardParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct A2aForwardParams {
    pub agent: ::std::string::String,
    pub context_id: ::std::string::String,
    pub input_id: ::std::string::String,
    pub peer: ::std::string::String,
    pub tenant: ::std::string::String,
    pub text: ::std::string::String,
}
///`A2aForwardResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct A2aForwardResult {
    pub admission_id: ::std::string::String,
    pub authority_epoch: i64,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub execution_generation: ::std::option::Option<i64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub outcome: ::std::option::Option<::std::string::String>,
    #[serde(rename = "ref")]
    pub ref_: CanonicalSessionRef,
    pub result: ::serde_json::Value,
    pub sequence: i64,
    pub session_id: ::std::string::String,
    pub status: A2aForwardResultStatus,
}
///`A2aForwardResultStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum A2aForwardResultStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "started")]
    Started,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "terminal")]
    Terminal,
}
impl ::std::fmt::Display for A2aForwardResultStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Started => f.write_str("started"),
            Self::Unknown => f.write_str("unknown"),
            Self::Terminal => f.write_str("terminal"),
        }
    }
}
impl ::std::str::FromStr for A2aForwardResultStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "started" => Ok(Self::Started),
            "unknown" => Ok(Self::Unknown),
            "terminal" => Ok(Self::Terminal),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for A2aForwardResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for A2aForwardResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`AccountOwner`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AccountOwner {
    #[serde(rename = "type")]
    pub type_: AccountOwnerType,
}
///`AccountOwnerType`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum AccountOwnerType {
    #[serde(rename = "account")]
    Account,
}
impl ::std::fmt::Display for AccountOwnerType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Account => f.write_str("account"),
        }
    }
}
impl ::std::str::FromStr for AccountOwnerType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "account" => Ok(Self::Account),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for AccountOwnerType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for AccountOwnerType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ActiveIdResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ActiveIdResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub active_id: ::std::option::Option<::std::string::String>,
}
/**One live child from ``tools/delegate_tool_registry.py::list_active_subagents`` (the record
is extended by the child runner — ``missed_steer`` etc. — so it stays open).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ActiveSubagent {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub delegation_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub depth: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub goal: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub owner_agent_session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub parent_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    pub subagent_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_count: ::std::option::Option<i64>,
}
///``gateway/session_contract.py::AdmissionReceipt`` as ``dataclasses.asdict`` sends it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AdmissionStatus {
    pub admission_id: ::std::string::String,
    pub authority_epoch: i64,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub execution_generation: ::std::option::Option<i64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub outcome: ::std::option::Option<::std::string::String>,
    #[serde(rename = "ref")]
    pub ref_: CanonicalSessionRef,
    pub sequence: i64,
    pub status: AdmissionStatusStatus,
}
///`AdmissionStatusStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum AdmissionStatusStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "started")]
    Started,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "terminal")]
    Terminal,
}
impl ::std::fmt::Display for AdmissionStatusStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Started => f.write_str("started"),
            Self::Unknown => f.write_str("unknown"),
            Self::Terminal => f.write_str("terminal"),
        }
    }
}
impl ::std::str::FromStr for AdmissionStatusStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "started" => Ok(Self::Started),
            "unknown" => Ok(Self::Unknown),
            "terminal" => Ok(Self::Terminal),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for AdmissionStatusStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for AdmissionStatusStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``methods_tools._plugin_rows`` + ``plugins_cmd_catalog.catalog_row_fields`` provenance.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AgentPluginRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub catalog_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub catalog_sha: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub catalog_tier: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub catalog_version: ::std::option::Option<::std::string::String>,
    pub description: ::std::string::String,
    pub has_desktop_half: bool,
    pub install_dir: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub installed_sha: ::std::option::Option<::std::string::String>,
    pub key: ::std::string::String,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pinned_sha: ::std::option::Option<::std::string::String>,
    pub portable: bool,
    pub servers: ::std::vec::Vec<PluginServerRow>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub settings_schema: ::std::option::Option<::std::vec::Vec<PluginSettingField>>,
    pub source: ::std::string::String,
    pub status: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub tools: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub update_available: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub update_target: ::std::option::Option<::std::string::String>,
    pub version: ::std::string::String,
}
/**A session-authority local-viewer turn: one line the agent printed through ``_print_fn``
(subagent completion, compaction, errors, budget notices), which main's classic CLI rendered
through ``_agent_status_print``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AgentPrintPayload {
    pub text: ::std::string::String,
}
///`AgentProcessRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AgentProcessRow {
    pub command: ::std::string::String,
    pub session_id: ::std::string::String,
    pub status: ::std::string::String,
    pub uptime: i64,
}
///`AgentsListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct AgentsListParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`AgentsListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct AgentsListResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub processes: ::std::vec::Vec<AgentProcessRow>,
}
///`ApprovalAccessLevel`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ApprovalAccessLevel {
    #[serde(rename = "read")]
    Read,
    #[serde(rename = "read_write")]
    ReadWrite,
}
impl ::std::fmt::Display for ApprovalAccessLevel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Read => f.write_str("read"),
            Self::ReadWrite => f.write_str("read_write"),
        }
    }
}
impl ::std::str::FromStr for ApprovalAccessLevel {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "read" => Ok(Self::Read),
            "read_write" => Ok(Self::ReadWrite),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ApprovalAccessLevel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ApprovalAccessLevel {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``session_lifecycle._announce_cancelled_gateway_approvals`` (broadcast).

One frame for every pending approval dropped by an interrupt / reap / teardown (#106678) — the
deny-resolve is silent without it, so a reconnecting client's prompt looks lost rather than cancelled.
``cancelled_count`` is the number of dropped entries; ``request_ids`` omits empty/missing ids, so the
two can disagree when an entry has no request_id.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApprovalCancelledPayload {
    pub cancelled_count: i64,
    pub reason: ::std::string::String,
    pub request_ids: ::std::vec::Vec<::std::string::String>,
    pub session_id: ::std::string::String,
    pub stored_session_id: ::std::string::String,
}
///`ApprovalChoice`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ApprovalChoice {
    #[serde(rename = "once")]
    Once,
    #[serde(rename = "session")]
    Session,
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "deny")]
    Deny,
}
impl ::std::fmt::Display for ApprovalChoice {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Once => f.write_str("once"),
            Self::Session => f.write_str("session"),
            Self::Always => f.write_str("always"),
            Self::Deny => f.write_str("deny"),
        }
    }
}
impl ::std::str::FromStr for ApprovalChoice {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "once" => Ok(Self::Once),
            "session" => Ok(Self::Session),
            "always" => Ok(Self::Always),
            "deny" => Ok(Self::Deny),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ApprovalChoice {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ApprovalChoice {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ApprovalKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ApprovalKind {
    #[serde(rename = "command")]
    Command,
    #[serde(rename = "access")]
    Access,
    #[serde(rename = "network")]
    Network,
}
impl ::std::fmt::Display for ApprovalKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Command => f.write_str("command"),
            Self::Access => f.write_str("access"),
            Self::Network => f.write_str("network"),
        }
    }
}
impl ::std::str::FromStr for ApprovalKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "command" => Ok(Self::Command),
            "access" => Ok(Self::Access),
            "network" => Ok(Self::Network),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ApprovalKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ApprovalKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ApprovalPendingParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApprovalPendingParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`ApprovalPendingResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApprovalPendingResult {
    pub approvals: ::std::vec::Vec<PendingApproval>,
}
///`ApprovalReceivedParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApprovalReceivedParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub request_id: ::std::string::String,
    pub session_id: ::std::string::String,
}
///`ApprovalReceivedResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApprovalReceivedResult {
    pub acknowledged: bool,
}
/**``tui_gateway/server.py::_approval_request_payload`` — the command is redacted server-side.

``kind`` selects the card; absent means ``command``. A sandbox asks for a folder with
``access`` (``path``, and ``access`` read or read_write) and for a site with ``network``
(``host``, and an optional display ``label``). ``risk`` is one short line shown under the
folder or site. On those two kinds ``once`` allows until the sandbox is switched off and
``always`` saves the rule; a ``deny`` answer may carry the user's ``reason``.

An ``access`` request without a ``path`` and a ``network`` request without a ``host`` are
refused: the desktop answers with an error and shows no card. A card that outlives its turn
stays on screen only while its sender lists it in ``approval.pending``: the desktop removes
a card that list does not name.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApprovalRequestParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub access: ::std::option::Option<ApprovalAccessLevel>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub allow_permanent: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub allow_session: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub choices: ::std::vec::Vec<ApprovalChoice>,
    #[serde(default)]
    pub command: ::std::string::String,
    #[serde(default)]
    pub description: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub gateway_session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub host: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<ApprovalKind>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    pub request_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub risk: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub smart_denied: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_name: ::std::option::Option<::std::string::String>,
}
/**``choice`` is one of the offered ``approval`` choices (once / session / always / deny); ``all``
resolves every pending approval, ``request_id`` a specific one, neither the oldest. ``reason`` is
why the user denied an ``access`` or ``network`` card; command approvals ignore it.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApprovalRespondParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub all: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub choice: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub request_id: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`ApprovalRespondResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApprovalRespondResult {
    pub resolved: i64,
}
///``reason``: why the user denied an ``access`` or ``network`` card; command approvals ignore it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ApprovalResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub all: ::std::option::Option<bool>,
    pub choice: ApprovalChoice,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
}
///`ArgumentMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ArgumentMode {
    #[serde(rename = "options")]
    Options,
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "mixed")]
    Mixed,
}
impl ::std::fmt::Display for ArgumentMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Options => f.write_str("options"),
            Self::Text => f.write_str("text"),
            Self::Mixed => f.write_str("mixed"),
        }
    }
}
impl ::std::str::FromStr for ArgumentMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "options" => Ok(Self::Options),
            "text" => Ok(Self::Text),
            "mixed" => Ok(Self::Mixed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ArgumentMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ArgumentMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``methods_prompt.py::_attached_image_result``: the image is queued for the next turn.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AttachedImageResult {
    pub attached: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub bytes: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub height: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub remainder: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub token_estimate: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub width: ::std::option::Option<i64>,
}
///A crash-interrupted turn was scheduled to continue right after this resume.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct AutoContinue {
    pub attempt: i64,
    pub interrupted_at: f64,
}
///`AutoReloadCardKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum AutoReloadCardKind {
    #[serde(rename = "canonical")]
    Canonical,
    #[serde(rename = "distinct")]
    Distinct,
    #[serde(rename = "none")]
    None,
}
impl ::std::fmt::Display for AutoReloadCardKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Canonical => f.write_str("canonical"),
            Self::Distinct => f.write_str("distinct"),
            Self::None => f.write_str("none"),
        }
    }
}
impl ::std::str::FromStr for AutoReloadCardKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "canonical" => Ok(Self::Canonical),
            "distinct" => Ok(Self::Distinct),
            "none" => Ok(Self::None),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for AutoReloadCardKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for AutoReloadCardKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``agent/battery.py::battery_category`` colour bucket.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum BatteryCategory {
    #[serde(rename = "good")]
    Good,
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "bad")]
    Bad,
    #[serde(rename = "critical")]
    Critical,
    #[serde(rename = "dim")]
    Dim,
}
impl ::std::fmt::Display for BatteryCategory {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Good => f.write_str("good"),
            Self::Warn => f.write_str("warn"),
            Self::Bad => f.write_str("bad"),
            Self::Critical => f.write_str("critical"),
            Self::Dim => f.write_str("dim"),
        }
    }
}
impl ::std::str::FromStr for BatteryCategory {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "good" => Ok(Self::Good),
            "warn" => Ok(Self::Warn),
            "bad" => Ok(Self::Bad),
            "critical" => Ok(Self::Critical),
            "dim" => Ok(Self::Dim),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BatteryCategory {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BatteryCategory {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`BillingAutoReload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingAutoReload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub card: ::std::option::Option<BillingAutoReloadCard>,
    pub enabled: bool,
    pub reload_to_display: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reload_to_usd: ::std::option::Option<::std::string::String>,
    pub threshold_display: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub threshold_usd: ::std::option::Option<::std::string::String>,
}
///Only ``distinct`` carries the payment-method identity.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingAutoReloadCard {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub brand: ::std::option::Option<::std::string::String>,
    pub kind: AutoReloadCardKind,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last4: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub payment_method_id: ::std::option::Option<::std::string::String>,
}
///`BillingAutoReloadParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingAutoReloadParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::billing_auto_reload_params_threshold")]
    pub threshold: BillingAutoReloadParamsThreshold,
    #[serde(default = "defaults::billing_auto_reload_params_top_up_amount")]
    pub top_up_amount: BillingAutoReloadParamsTopUpAmount,
}
impl ::std::default::Default for BillingAutoReloadParams {
    fn default() -> Self {
        Self {
            enabled: Default::default(),
            profile: Default::default(),
            threshold: defaults::billing_auto_reload_params_threshold(),
            top_up_amount: defaults::billing_auto_reload_params_top_up_amount(),
        }
    }
}
///`BillingAutoReloadParamsThreshold`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BillingAutoReloadParamsThreshold {
    Number(f64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for BillingAutoReloadParamsThreshold {
    fn default() -> Self {
        BillingAutoReloadParamsThreshold::Null
    }
}
impl ::std::convert::From<f64> for BillingAutoReloadParamsThreshold {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///`BillingAutoReloadParamsTopUpAmount`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BillingAutoReloadParamsTopUpAmount {
    Number(f64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for BillingAutoReloadParamsTopUpAmount {
    fn default() -> Self {
        BillingAutoReloadParamsTopUpAmount::Null
    }
}
impl ::std::convert::From<f64> for BillingAutoReloadParamsTopUpAmount {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///``agent/billing_links.py::BillingBlock.to_dict`` (+ ``unverified`` from conversation_loop).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingBlock {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub billing_url: ::std::option::Option<::std::string::String>,
    pub is_nous: bool,
    pub message: ::std::string::String,
    pub model: ::std::string::String,
    pub provider: ::std::string::String,
    pub provider_label: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unverified: ::std::option::Option<bool>,
}
///`BillingCardInfo`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingCardInfo {
    pub brand: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    pub last4: ::std::string::String,
    pub masked: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resolved_via: ::std::option::Option<::std::string::String>,
}
///`BillingChargeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingChargeParams {
    #[serde(default = "defaults::billing_charge_params_amount_usd")]
    pub amount_usd: BillingChargeParamsAmountUsd,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idempotency_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for BillingChargeParams {
    fn default() -> Self {
        Self {
            amount_usd: defaults::billing_charge_params_amount_usd(),
            idempotency_key: Default::default(),
            profile: Default::default(),
        }
    }
}
///`BillingChargeParamsAmountUsd`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BillingChargeParamsAmountUsd {
    Number(f64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for BillingChargeParamsAmountUsd {
    fn default() -> Self {
        BillingChargeParamsAmountUsd::Null
    }
}
impl ::std::convert::From<f64> for BillingChargeParamsAmountUsd {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///``202 {chargeId}`` — money is not confirmed yet; poll ``billing.charge_status``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingChargeResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actor: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub charge_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idempotency_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub payload: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portal_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recovery: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::billing_charge_result_retry_after")]
    pub retry_after: BillingChargeResultRetryAfter,
}
///`BillingChargeResultRetryAfter`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BillingChargeResultRetryAfter {
    Integer(i64),
    Number(f64),
    Null,
}
impl ::std::default::Default for BillingChargeResultRetryAfter {
    fn default() -> Self {
        BillingChargeResultRetryAfter::Null
    }
}
impl ::std::convert::From<i64> for BillingChargeResultRetryAfter {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for BillingChargeResultRetryAfter {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///`BillingChargeStatusParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct BillingChargeStatusParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub charge_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///Single status read (pending | settled | failed); the caller drives the poll cadence.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingChargeStatusResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actor: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::billing_charge_status_result_amount_usd")]
    pub amount_usd: BillingChargeStatusResultAmountUsd,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub payload: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portal_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recovery: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::billing_charge_status_result_retry_after")]
    pub retry_after: BillingChargeStatusResultRetryAfter,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub settled_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
}
///`BillingChargeStatusResultAmountUsd`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BillingChargeStatusResultAmountUsd {
    String(::std::string::String),
    Number(f64),
    Null,
}
impl ::std::default::Default for BillingChargeStatusResultAmountUsd {
    fn default() -> Self {
        BillingChargeStatusResultAmountUsd::Null
    }
}
impl ::std::convert::From<f64> for BillingChargeStatusResultAmountUsd {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///`BillingChargeStatusResultRetryAfter`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BillingChargeStatusResultRetryAfter {
    Integer(i64),
    Number(f64),
    Null,
}
impl ::std::default::Default for BillingChargeStatusResultRetryAfter {
    fn default() -> Self {
        BillingChargeStatusResultRetryAfter::Null
    }
}
impl ::std::convert::From<i64> for BillingChargeStatusResultRetryAfter {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for BillingChargeStatusResultRetryAfter {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///`BillingKeepGoingOnCreditsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct BillingKeepGoingOnCreditsParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`BillingMonthlyCap`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingMonthlyCap {
    pub is_default_ceiling: bool,
    pub limit_display: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit_usd: ::std::option::Option<::std::string::String>,
    pub spent_display: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub spent_this_month_usd: ::std::option::Option<::std::string::String>,
}
///A write with no success payload beyond ``ok``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingMutationResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actor: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub payload: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portal_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recovery: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::billing_mutation_result_retry_after")]
    pub retry_after: BillingMutationResultRetryAfter,
}
///`BillingMutationResultRetryAfter`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BillingMutationResultRetryAfter {
    Integer(i64),
    Number(f64),
    Null,
}
impl ::std::default::Default for BillingMutationResultRetryAfter {
    fn default() -> Self {
        BillingMutationResultRetryAfter::Null
    }
}
impl ::std::convert::From<i64> for BillingMutationResultRetryAfter {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for BillingMutationResultRetryAfter {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
/**``_serialize_payment_method``: each kind emits only its own fields (a ``card`` never carries
``email``; ``unknown`` carries what the server called it in ``raw_kind``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingPaymentMethod {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub brand: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub email: ::std::option::Option<::std::string::String>,
    pub kind: PaymentMethodKind,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last4: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub raw_kind: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resolved_via: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub wallet: ::std::option::Option<::std::string::String>,
}
///``_billing_pending_change``: ``message`` + the raw NAS body in ``payload`` on success.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingPendingChangeResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actor: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub payload: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portal_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recovery: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::billing_pending_change_result_retry_after")]
    pub retry_after: BillingPendingChangeResultRetryAfter,
}
///`BillingPendingChangeResultRetryAfter`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BillingPendingChangeResultRetryAfter {
    Integer(i64),
    Number(f64),
    Null,
}
impl ::std::default::Default for BillingPendingChangeResultRetryAfter {
    fn default() -> Self {
        BillingPendingChangeResultRetryAfter::Null
    }
}
impl ::std::convert::From<i64> for BillingPendingChangeResultRetryAfter {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for BillingPendingChangeResultRetryAfter {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
/**``_serialize_billing_state`` (money as strings); the ``except`` fallback emits only
``ok / logged_in / free_tier_account / error``, so everything else is optional.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingStateResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub auto_reload: ::std::option::Option<BillingAutoReload>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub balance_display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub balance_usd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub can_change_plan: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub can_charge: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub card: ::std::option::Option<BillingCardInfo>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub charge_presets: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub charge_presets_display: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cli_billing_enabled: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub free_tier_account: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub free_tier_model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub is_admin: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub keep_going_on_credits: ::std::option::Option<bool>,
    pub logged_in: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub max_usd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub min_usd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub monthly_cap: ::std::option::Option<BillingMonthlyCap>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub org_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub org_slug: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub payment_method: ::std::option::Option<BillingPaymentMethod>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_usage: ::std::option::Option<PlanUsage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portal_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub role: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<UsageModel>,
}
///`BillingStepUpParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct BillingStepUpParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///``granted`` false when the server downscopes (also on every error envelope).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingStepUpResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actor: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub granted: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub payload: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portal_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recovery: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::billing_step_up_result_retry_after")]
    pub retry_after: BillingStepUpResultRetryAfter,
}
///`BillingStepUpResultRetryAfter`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum BillingStepUpResultRetryAfter {
    Integer(i64),
    Number(f64),
    Null,
}
impl ::std::default::Default for BillingStepUpResultRetryAfter {
    fn default() -> Self {
        BillingStepUpResultRetryAfter::Null
    }
}
impl ::std::convert::From<i64> for BillingStepUpResultRetryAfter {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for BillingStepUpResultRetryAfter {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///``methods_session`` billing.step_up on_verification.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BillingStepUpVerificationPayload {
    pub user_code: ::std::string::String,
    pub verification_url: ::std::string::String,
}
///``profile`` is the SENDER bot; it routes the call to that profile's connection.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct BotDeliveryListParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`BotDeliveryListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BotDeliveryListResult {
    pub deliveries: ::std::vec::Vec<BotDeliveryRow>,
    pub sender: ::std::string::String,
}
/**``tools/bot_delivery_status.py::list_sender_deliveries``. ``since`` is the receipt's last
write (epoch seconds); ``waiting_on`` is set for ``waiting_on_you``, ``reason`` (+ ``error``)
for ``failed`` — ``unknown_outcome`` means the target may have acted: never resend it.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BotDeliveryRow {
    pub delivery_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    pub preview: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    pub since: f64,
    pub state: BotDeliveryState,
    pub target: ::std::string::String,
    pub target_handle: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub waiting_on: ::std::option::Option<::std::string::String>,
}
///`BotDeliveryState`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum BotDeliveryState {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "claimed")]
    Claimed,
    #[serde(rename = "working")]
    Working,
    #[serde(rename = "waiting_on_you")]
    WaitingOnYou,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::fmt::Display for BotDeliveryState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Claimed => f.write_str("claimed"),
            Self::Working => f.write_str("working"),
            Self::WaitingOnYou => f.write_str("waiting_on_you"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for BotDeliveryState {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "claimed" => Ok(Self::Claimed),
            "working" => Ok(Self::Working),
            "waiting_on_you" => Ok(Self::WaitingOnYou),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BotDeliveryState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BotDeliveryState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``profile`` here is the TARGET profile on this gateway (also what the desktop route wrapper adds).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BotRelayDeliverParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub from_connection: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub from_handle: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub from_profile: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    pub message: ::std::string::String,
    pub profile: ::std::string::String,
}
/**A delivery's receipt from the target profile's authority (``gateway/session_bot.py``), the same
on the canonical door and across this relay bridge. It names its admission, unless ``refused``: a
terminal ``failed`` receipt for a delivery that was never admitted (refused by the FIFO, or settled
as not sent), which the relay settles as the sender's answer.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BotRelayDeliverResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub admission_id: ::std::option::Option<::std::string::String>,
    pub delivery_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    pub message: ::std::string::String,
    pub profile_home: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub refused: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reply: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub retry_admission_id: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    pub status: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target_state: ::std::option::Option<BotRelayDeliverResultTargetState>,
}
///`BotRelayDeliverResultTargetState`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum BotRelayDeliverResultTargetState {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "working")]
    Working,
    #[serde(rename = "waiting_approval")]
    WaitingApproval,
    #[serde(rename = "waiting_clarify")]
    WaitingClarify,
    #[serde(rename = "paused")]
    Paused,
}
impl ::std::fmt::Display for BotRelayDeliverResultTargetState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Idle => f.write_str("idle"),
            Self::Working => f.write_str("working"),
            Self::WaitingApproval => f.write_str("waiting_approval"),
            Self::WaitingClarify => f.write_str("waiting_clarify"),
            Self::Paused => f.write_str("paused"),
        }
    }
}
impl ::std::str::FromStr for BotRelayDeliverResultTargetState {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "idle" => Ok(Self::Idle),
            "working" => Ok(Self::Working),
            "waiting_approval" => Ok(Self::WaitingApproval),
            "waiting_clarify" => Ok(Self::WaitingClarify),
            "paused" => Ok(Self::Paused),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BotRelayDeliverResultTargetState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for BotRelayDeliverResultTargetState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`BotRelayOutboxDrainParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct BotRelayOutboxDrainParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`BotRelayOutboxDrainResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BotRelayOutboxDrainResult {
    pub envelopes: ::std::vec::Vec<RelayEnvelope>,
}
///`BotRelayReplyParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BotRelayReplyParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reply: ::std::option::Option<::std::string::String>,
}
///`BotRelayRosterSyncParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct BotRelayRosterSyncParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub agents: ::std::option::Option<::std::vec::Vec<RelayAgentRow>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`BotRelayRosterSyncResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BotRelayRosterSyncResult {
    pub count: i64,
}
///`BrowserAction`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum BrowserAction {
    #[serde(rename = "status")]
    Status,
    #[serde(rename = "connect")]
    Connect,
    #[serde(rename = "disconnect")]
    Disconnect,
}
impl ::std::fmt::Display for BrowserAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Status => f.write_str("status"),
            Self::Connect => f.write_str("connect"),
            Self::Disconnect => f.write_str("disconnect"),
        }
    }
}
impl ::std::str::FromStr for BrowserAction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "status" => Ok(Self::Status),
            "connect" => Ok(Self::Connect),
            "disconnect" => Ok(Self::Disconnect),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for BrowserAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for BrowserAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`BrowserManageParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BrowserManageParams {
    #[serde(default = "defaults::browser_manage_params_action")]
    pub action: BrowserAction,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for BrowserManageParams {
    fn default() -> Self {
        Self {
            action: defaults::browser_manage_params_action(),
            profile: Default::default(),
            session_id: Default::default(),
            url: Default::default(),
        }
    }
}
///`BrowserManageResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BrowserManageResult {
    pub connected: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub messages: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
}
///``methods_browser`` announce(); ``level``: info | warn | error.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct BrowserProgressPayload {
    pub level: ::std::string::String,
    pub message: ::std::string::String,
}
///`CanonicalApprovalParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalApprovalParams {
    pub choice: ::std::string::String,
    pub execution_generation: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub prompt_id: ::std::string::String,
    pub session_id: ::std::string::String,
}
///`CanonicalAttachedImageResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalAttachedImageResult {
    pub attached: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub bytes: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub height: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub mime: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub remainder: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub token_estimate: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub width: ::std::option::Option<i64>,
}
///`CanonicalAttachment`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalAttachment {
    pub mime: ::std::string::String,
    pub path: ::std::string::String,
}
///`CanonicalBotCancelParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalBotCancelParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub author_id: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
/**``gateway/session_bot_cancel.py``: ``cancelled`` (withdrawn before it ran, or its pending
automatic retry withdrawn), ``stopping`` (its running turn was told to stop), or ``finished``
(nothing left to cancel); ``receipt_status`` is the delivery receipt's status after it.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalBotCancelResult {
    pub delivery_id: ::std::string::String,
    pub receipt_status: ::std::string::String,
    pub status: CanonicalBotCancelResultStatus,
}
///`CanonicalBotCancelResultStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalBotCancelResultStatus {
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "stopping")]
    Stopping,
    #[serde(rename = "finished")]
    Finished,
}
impl ::std::fmt::Display for CanonicalBotCancelResultStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Cancelled => f.write_str("cancelled"),
            Self::Stopping => f.write_str("stopping"),
            Self::Finished => f.write_str("finished"),
        }
    }
}
impl ::std::str::FromStr for CanonicalBotCancelResultStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "cancelled" => Ok(Self::Cancelled),
            "stopping" => Ok(Self::Stopping),
            "finished" => Ok(Self::Finished),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalBotCancelResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CanonicalBotCancelResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalBotDeliverParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalBotDeliverParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub author: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    pub id: ::std::string::String,
    pub message: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub notification_category: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
/**A client naming itself: ``name`` matches ``[a-z0-9][a-z0-9._-]{0,63}``, ``version`` is 1-64
printable ASCII without spaces, ``kind`` is 1-32 characters (``desktop``, ``webapp``, ``tui`` and
``mobile`` are known; another is kept off the label, not refused). Attribution only: on
``session.create`` (owners advertising ``session-client-v1``) and in the per-connection hello
(``client.capabilities`` ``client``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalClientIdentity {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
/**The client a session's creator declared itself as (``session.create`` ``client``); ``kind`` only
when it named one this owner knows.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalClientLabel {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
}
///`CanonicalConfigGetResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CanonicalConfigGetResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub config: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub home: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mcp_rev: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mtime: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub options: ::std::option::Option<
        ::std::vec::Vec<CanonicalConfigGetResultOptionsItem>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub providers: ::std::option::Option<::std::vec::Vec<ConfigProviderRef>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scope: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_progress: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub value: ::std::option::Option<::std::string::String>,
}
///`CanonicalConfigGetResultOptionsItem`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalConfigGetResultOptionsItem {
    #[serde(rename = "normal")]
    Normal,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "cold")]
    Cold,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}
impl ::std::fmt::Display for CanonicalConfigGetResultOptionsItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Normal => f.write_str("normal"),
            Self::Fast => f.write_str("fast"),
            Self::Auto => f.write_str("auto"),
            Self::Cold => f.write_str("cold"),
            Self::Ultrafast => f.write_str("ultrafast"),
        }
    }
}
impl ::std::str::FromStr for CanonicalConfigGetResultOptionsItem {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "normal" => Ok(Self::Normal),
            "fast" => Ok(Self::Fast),
            "auto" => Ok(Self::Auto),
            "cold" => Ok(Self::Cold),
            "ultrafast" => Ok(Self::Ultrafast),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalConfigGetResultOptionsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CanonicalConfigGetResultOptionsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**Session controls (``busy`` / ``verbose`` / ``yolo`` / ``show_reasoning`` / ``service_tier``, which
need ``session_id``) and the TUI's profile preferences (``gateway/session_tui_config.py``;
``session_id`` optional). ``model`` is recognised only to be refused with
``use_session_mutation_model``: a model pick is the revision-fenced ``session.mutate`` operation,
never a config write.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalConfigSetParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm_expensive_model: ::std::option::Option<bool>,
    pub key: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scope: ::std::option::Option<CanonicalConfigSetParamsScope>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::canonical_config_set_params_value")]
    pub value: ::serde_json::Value,
}
///`CanonicalConfigSetParamsScope`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalConfigSetParamsScope {
    #[serde(rename = "session")]
    Session,
    #[serde(rename = "global")]
    Global,
}
impl ::std::fmt::Display for CanonicalConfigSetParamsScope {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Session => f.write_str("session"),
            Self::Global => f.write_str("global"),
        }
    }
}
impl ::std::str::FromStr for CanonicalConfigSetParamsScope {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "session" => Ok(Self::Session),
            "global" => Ok(Self::Global),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalConfigSetParamsScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CanonicalConfigSetParamsScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalControlParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalControlParams {
    pub execution_generation: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`CanonicalCorrectionAck`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalCorrectionAck {
    pub authority_epoch: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub delivered: ::std::option::Option<bool>,
    pub execution_generation: i64,
    pub status: CanonicalCorrectionAckStatus,
    pub text: ::std::string::String,
}
///`CanonicalCorrectionAckStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalCorrectionAckStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "redirected")]
    Redirected,
    #[serde(rename = "rejected")]
    Rejected,
}
impl ::std::fmt::Display for CanonicalCorrectionAckStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Redirected => f.write_str("redirected"),
            Self::Rejected => f.write_str("rejected"),
        }
    }
}
impl ::std::str::FromStr for CanonicalCorrectionAckStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "redirected" => Ok(Self::Redirected),
            "rejected" => Ok(Self::Rejected),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalCorrectionAckStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CanonicalCorrectionAckStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalCorrectionParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalCorrectionParams {
    pub execution_generation: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    pub text: ::std::string::String,
}
/**``session.steer`` / ``session.redirect``: the correction verdict, or ``{voice_stopped: true}``
when the busy-time text was a bare stop phrase that ended the LOCAL voice chat.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum CanonicalCorrectionResult {
    CorrectionAck(CanonicalCorrectionAck),
    VoiceStopped(CanonicalVoiceStopped),
}
impl ::std::convert::From<CanonicalCorrectionAck> for CanonicalCorrectionResult {
    fn from(value: CanonicalCorrectionAck) -> Self {
        Self::CorrectionAck(value)
    }
}
impl ::std::convert::From<CanonicalVoiceStopped> for CanonicalCorrectionResult {
    fn from(value: CanonicalVoiceStopped) -> Self {
        Self::VoiceStopped(value)
    }
}
///`CanonicalCreateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalCreateParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub accept_hooks: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub api_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base_url: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub checkpoints: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub client: ::std::option::Option<CanonicalClientIdentity>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub client_env: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd_explicit: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub editor: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub follow_profile_config: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub ignore_rules: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub ignore_user_config: bool,
    #[serde(default = "defaults::canonical_create_params_max_turns")]
    pub max_turns: CanonicalCreateParamsMaxTurns,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub pass_session_id: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub request_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub row_cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub run_budget: ::std::option::Option<f64>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub safe_mode: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub service_tier: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skills: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(default = "defaults::canonical_create_params_source")]
    pub source: CanonicalCreateParamsSource,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub toolsets: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub verbose: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub yolo: bool,
}
impl ::std::default::Default for CanonicalCreateParams {
    fn default() -> Self {
        Self {
            accept_hooks: Default::default(),
            api_key: Default::default(),
            base_url: Default::default(),
            checkpoints: Default::default(),
            client: Default::default(),
            client_env: Default::default(),
            cwd: Default::default(),
            cwd_explicit: Default::default(),
            editor: Default::default(),
            follow_profile_config: Default::default(),
            hidden: Default::default(),
            ignore_rules: Default::default(),
            ignore_user_config: Default::default(),
            max_turns: defaults::canonical_create_params_max_turns(),
            model: Default::default(),
            pass_session_id: Default::default(),
            profile: Default::default(),
            provider: Default::default(),
            reasoning: Default::default(),
            request_id: Default::default(),
            row_cwd: Default::default(),
            run_budget: Default::default(),
            safe_mode: Default::default(),
            service_tier: Default::default(),
            skills: Default::default(),
            source: defaults::canonical_create_params_source(),
            title: Default::default(),
            toolsets: Default::default(),
            verbose: Default::default(),
            yolo: Default::default(),
        }
    }
}
///`CanonicalCreateParamsMaxTurns`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum CanonicalCreateParamsMaxTurns {
    Integer(i64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for CanonicalCreateParamsMaxTurns {
    fn default() -> Self {
        CanonicalCreateParamsMaxTurns::Null
    }
}
impl ::std::convert::From<i64> for CanonicalCreateParamsMaxTurns {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///`CanonicalCreateParamsSource`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalCreateParamsSource {
    #[serde(rename = "cli")]
    Cli,
    #[serde(rename = "tui")]
    Tui,
    #[serde(rename = "gui")]
    Gui,
    #[serde(rename = "acp")]
    Acp,
    #[serde(rename = "tool")]
    Tool,
    #[serde(rename = "oneshot")]
    Oneshot,
}
impl ::std::fmt::Display for CanonicalCreateParamsSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Cli => f.write_str("cli"),
            Self::Tui => f.write_str("tui"),
            Self::Gui => f.write_str("gui"),
            Self::Acp => f.write_str("acp"),
            Self::Tool => f.write_str("tool"),
            Self::Oneshot => f.write_str("oneshot"),
        }
    }
}
impl ::std::str::FromStr for CanonicalCreateParamsSource {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "cli" => Ok(Self::Cli),
            "tui" => Ok(Self::Tui),
            "gui" => Ok(Self::Gui),
            "acp" => Ok(Self::Acp),
            "tool" => Ok(Self::Tool),
            "oneshot" => Ok(Self::Oneshot),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalCreateParamsSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CanonicalCreateParamsSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for CanonicalCreateParamsSource {
    fn default() -> Self {
        CanonicalCreateParamsSource::Cli
    }
}
///`CanonicalEventsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalEventsParams {
    #[serde(default)]
    pub last_seen: i64,
    #[serde(default)]
    pub last_sequence: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub replay_epoch: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`CanonicalEventsResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalEventsResult {
    pub count: i64,
    pub epoch: ::std::string::String,
    pub events: ::std::vec::Vec<CanonicalReplayEvent>,
    pub last_sequence: i64,
    pub latest_seq: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub open_requests: ::std::option::Option<::std::vec::Vec<OpenRequestEntry>>,
    pub replay_epoch: ::std::string::String,
    pub snapshot_required: bool,
    pub truncated: bool,
}
///`CanonicalGroupsPeerInviteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalGroupsPeerInviteParams {
    pub authority_epoch: i64,
    pub authority_gateway_id: ::std::string::String,
    pub home_install_id: ::std::string::String,
    pub member_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status_ttl_seconds: ::std::option::Option<f64>,
    #[serde(default = "defaults::canonical_groups_peer_invite_params_ttl_seconds")]
    pub ttl_seconds: f64,
}
///`CanonicalGroupsPeerRegisterParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalGroupsPeerRegisterParams {
    pub catalog: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    pub grant: ::std::string::String,
    pub member_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
    pub target_profile: ::std::string::String,
    pub target_url: ::std::string::String,
}
///`CanonicalGroupsPeerRevokeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalGroupsPeerRevokeParams {
    pub grant: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`CanonicalListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalListParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cursor: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub include_hidden: bool,
    #[serde(default = "defaults::default_u64::<i64, 200>")]
    pub limit: i64,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub picker: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub query: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::canonical_list_params_scope")]
    pub scope: CanonicalListParamsScope,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub workspace: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for CanonicalListParams {
    fn default() -> Self {
        Self {
            cursor: Default::default(),
            include_hidden: Default::default(),
            limit: defaults::default_u64::<i64, 200>(),
            picker: Default::default(),
            profile: Default::default(),
            query: Default::default(),
            scope: defaults::canonical_list_params_scope(),
            title: Default::default(),
            workspace: Default::default(),
        }
    }
}
///`CanonicalListParamsScope`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalListParamsScope {
    #[serde(rename = "live")]
    Live,
    #[serde(rename = "stored")]
    Stored,
}
impl ::std::fmt::Display for CanonicalListParamsScope {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Live => f.write_str("live"),
            Self::Stored => f.write_str("stored"),
        }
    }
}
impl ::std::str::FromStr for CanonicalListParamsScope {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "live" => Ok(Self::Live),
            "stored" => Ok(Self::Stored),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalListParamsScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CanonicalListParamsScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for CanonicalListParamsScope {
    fn default() -> Self {
        CanonicalListParamsScope::Live
    }
}
///`CanonicalListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalListResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub next_cursor: ::std::option::Option<::std::string::String>,
    pub scope: CanonicalListResultScope,
    pub sessions: ::std::vec::Vec<CanonicalSessionListRow>,
}
///`CanonicalListResultScope`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalListResultScope {
    #[serde(rename = "stored")]
    Stored,
    #[serde(rename = "live")]
    Live,
}
impl ::std::fmt::Display for CanonicalListResultScope {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Stored => f.write_str("stored"),
            Self::Live => f.write_str("live"),
        }
    }
}
impl ::std::str::FromStr for CanonicalListResultScope {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "stored" => Ok(Self::Stored),
            "live" => Ok(Self::Live),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalListResultScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CanonicalListResultScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalModelOverride`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalModelOverride {
    pub model: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning: ::std::option::Option<::std::string::String>,
}
///`CanonicalPendingAdmission`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalPendingAdmission {
    pub admission_id: ::std::string::String,
    pub authority_epoch: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub controls: ::std::option::Option<
        ::std::vec::Vec<CanonicalPendingAdmissionControlsItem>,
    >,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub execution_generation: ::std::option::Option<i64>,
    pub input_id: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub outcome: ::std::option::Option<::std::string::String>,
    #[serde(rename = "ref")]
    pub ref_: CanonicalSessionRef,
    pub sequence: i64,
    pub status: CanonicalPendingAdmissionStatus,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub steering: ::std::option::Option<bool>,
    pub text: ::std::string::String,
}
///`CanonicalPendingAdmissionControlsItem`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalPendingAdmissionControlsItem {
    #[serde(rename = "steer")]
    Steer,
    #[serde(rename = "replace")]
    Replace,
}
impl ::std::fmt::Display for CanonicalPendingAdmissionControlsItem {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Steer => f.write_str("steer"),
            Self::Replace => f.write_str("replace"),
        }
    }
}
impl ::std::str::FromStr for CanonicalPendingAdmissionControlsItem {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "steer" => Ok(Self::Steer),
            "replace" => Ok(Self::Replace),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalPendingAdmissionControlsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CanonicalPendingAdmissionControlsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalPendingAdmissionStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalPendingAdmissionStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "started")]
    Started,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "terminal")]
    Terminal,
}
impl ::std::fmt::Display for CanonicalPendingAdmissionStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Started => f.write_str("started"),
            Self::Unknown => f.write_str("unknown"),
            Self::Terminal => f.write_str("terminal"),
        }
    }
}
impl ::std::str::FromStr for CanonicalPendingAdmissionStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "started" => Ok(Self::Started),
            "unknown" => Ok(Self::Unknown),
            "terminal" => Ok(Self::Terminal),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalPendingAdmissionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CanonicalPendingAdmissionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalPendingPrompt`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalPendingPrompt {
    pub choices: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub edit: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    pub execution_generation: i64,
    pub kind: CanonicalPendingPromptKind,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub multi_select: ::std::option::Option<bool>,
    pub prompt_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub question: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timeout_s: ::std::option::Option<i64>,
}
///`CanonicalPendingPromptKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalPendingPromptKind {
    #[serde(rename = "approval")]
    Approval,
    #[serde(rename = "clarify")]
    Clarify,
}
impl ::std::fmt::Display for CanonicalPendingPromptKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Approval => f.write_str("approval"),
            Self::Clarify => f.write_str("clarify"),
        }
    }
}
impl ::std::str::FromStr for CanonicalPendingPromptKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "approval" => Ok(Self::Approval),
            "clarify" => Ok(Self::Clarify),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalPendingPromptKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CanonicalPendingPromptKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalProfileRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalProfileRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub canonical_session: ::std::option::Option<ProfileCanonicalSession>,
    #[serde(default)]
    pub description: ::std::string::String,
    #[serde(default)]
    pub display_name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub has_avatar: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub is_default: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_session: ::std::option::Option<ProfileCanonicalSession>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    pub path: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub previous_names: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub skill_count: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ui_meta: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub ui_meta_revisions: ::std::collections::HashMap<::std::string::String, i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub worker_session: ::std::option::Option<ProfileWorkerSession>,
}
///`CanonicalProfilesParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalProfilesParams {
    #[serde(default = "defaults::default_bool::<true>")]
    pub include_sessions: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for CanonicalProfilesParams {
    fn default() -> Self {
        Self {
            include_sessions: defaults::default_bool::<true>(),
            profile: Default::default(),
        }
    }
}
///`CanonicalProfilesResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalProfilesResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub bot_mode_protocol: bool,
    #[serde(default)]
    pub install_id: ::std::string::String,
    pub profiles: ::std::vec::Vec<CanonicalProfileRow>,
}
///The edited prompt: admitted as a NEW admission (``submission_id``) at the FIFO tail.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalReplaceQueuedParams {
    pub admission_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub attachments: ::std::option::Option<::std::vec::Vec<CanonicalAttachment>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_kind: ::std::option::Option<CanonicalReplaceQueuedParamsDisplayKind>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    pub submission_id: ::std::string::String,
    pub text: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title_preview: ::std::option::Option<::std::string::String>,
}
///`CanonicalReplaceQueuedParamsDisplayKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalReplaceQueuedParamsDisplayKind {
    #[serde(rename = "hidden")]
    Hidden,
}
impl ::std::fmt::Display for CanonicalReplaceQueuedParamsDisplayKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Hidden => f.write_str("hidden"),
        }
    }
}
impl ::std::str::FromStr for CanonicalReplaceQueuedParamsDisplayKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "hidden" => Ok(Self::Hidden),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalReplaceQueuedParamsDisplayKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CanonicalReplaceQueuedParamsDisplayKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalReplayEvent`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalReplayEvent {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub admission_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub authority_epoch: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub execution_generation: ::std::option::Option<i64>,
    pub payload: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    pub replay_epoch: ::std::string::String,
    pub seq: i64,
    pub session_id: ::std::string::String,
    #[serde(rename = "type")]
    pub type_: ::std::string::String,
}
///`CanonicalResumeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CanonicalResumeParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub api_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub defer_history: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub display_projection: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub editor: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub latest: ::std::option::Option<CanonicalResumeParamsLatest>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub omit_messages: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub workspace: ::std::option::Option<::std::string::String>,
}
///`CanonicalResumeParamsLatest`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalResumeParamsLatest {
    #[serde(rename = "cli")]
    Cli,
    #[serde(rename = "tui")]
    Tui,
}
impl ::std::fmt::Display for CanonicalResumeParamsLatest {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Cli => f.write_str("cli"),
            Self::Tui => f.write_str("tui"),
        }
    }
}
impl ::std::str::FromStr for CanonicalResumeParamsLatest {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "cli" => Ok(Self::Cli),
            "tui" => Ok(Self::Tui),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalResumeParamsLatest {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CanonicalResumeParamsLatest {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalRoomApproveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalRoomApproveParams {
    pub choice: CanonicalRoomApproveParamsChoice,
    pub execution_generation: i64,
    pub member_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub request_id: ::std::string::String,
    pub room_id: ::std::string::String,
    pub task_id: ::std::string::String,
}
///`CanonicalRoomApproveParamsChoice`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalRoomApproveParamsChoice {
    #[serde(rename = "once")]
    Once,
    #[serde(rename = "deny")]
    Deny,
}
impl ::std::fmt::Display for CanonicalRoomApproveParamsChoice {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Once => f.write_str("once"),
            Self::Deny => f.write_str("deny"),
        }
    }
}
impl ::std::str::FromStr for CanonicalRoomApproveParamsChoice {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "once" => Ok(Self::Once),
            "deny" => Ok(Self::Deny),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalRoomApproveParamsChoice {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CanonicalRoomApproveParamsChoice {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalRoomAttemptParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalRoomAttemptParams {
    pub execution_generation: i64,
    pub member_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
    pub task_id: ::std::string::String,
}
///`CanonicalRoomCreateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalRoomCreateParams {
    pub members: ::std::vec::Vec<RoomMemberInput>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`CanonicalSessionHandle`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalSessionHandle {
    pub authority_epoch: i64,
    pub execution_generation: i64,
    pub execution_state: CanonicalSessionHandleExecutionState,
    pub instance_id: ::std::string::String,
    #[serde(rename = "ref")]
    pub ref_: CanonicalSessionRef,
    pub revision: i64,
}
///`CanonicalSessionHandleExecutionState`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalSessionHandleExecutionState {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "waiting")]
    Waiting,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "terminal")]
    Terminal,
}
impl ::std::fmt::Display for CanonicalSessionHandleExecutionState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Idle => f.write_str("idle"),
            Self::Running => f.write_str("running"),
            Self::Waiting => f.write_str("waiting"),
            Self::Unknown => f.write_str("unknown"),
            Self::Terminal => f.write_str("terminal"),
        }
    }
}
impl ::std::str::FromStr for CanonicalSessionHandleExecutionState {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "idle" => Ok(Self::Idle),
            "running" => Ok(Self::Running),
            "waiting" => Ok(Self::Waiting),
            "unknown" => Ok(Self::Unknown),
            "terminal" => Ok(Self::Terminal),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalSessionHandleExecutionState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CanonicalSessionHandleExecutionState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``gateway/session_local_inventory.py::snapshot_info``: ``local_session_info`` + the inventory.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalSessionInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub api_mode: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub archived: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub client: ::std::option::Option<CanonicalClientLabel>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub config_warning: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_length: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credential_hint: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    pub desktop_protocol: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub edit_approval_policy: ::std::option::Option<
        CanonicalSessionInfoEditApprovalPolicy,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled_toolsets: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fast: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_active_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub launch_request: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    pub lazy: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mcp_servers: ::std::option::Option<::std::vec::Vec<McpServerStatus>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    pub profile_id: ::std::string::String,
    pub profile_name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub project: ::std::option::Option<ProjectRef>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning_effort: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning_effort_wire: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub release_date: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub service_tier: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skills: ::std::option::Option<
        ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    >,
    pub source: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub system_prompt: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_availability: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_availability_warnings: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tools: ::std::option::Option<
        ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unknown_toolsets: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(default = "defaults::canonical_session_info_update_behind")]
    pub update_behind: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub update_command: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<Usage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub yolo: ::std::option::Option<bool>,
}
///`CanonicalSessionInfoEditApprovalPolicy`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalSessionInfoEditApprovalPolicy {
    #[serde(rename = "ask")]
    Ask,
    #[serde(rename = "workspace_session")]
    WorkspaceSession,
    #[serde(rename = "session")]
    Session,
}
impl ::std::fmt::Display for CanonicalSessionInfoEditApprovalPolicy {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ask => f.write_str("ask"),
            Self::WorkspaceSession => f.write_str("workspace_session"),
            Self::Session => f.write_str("session"),
        }
    }
}
impl ::std::str::FromStr for CanonicalSessionInfoEditApprovalPolicy {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ask" => Ok(Self::Ask),
            "workspace_session" => Ok(Self::WorkspaceSession),
            "session" => Ok(Self::Session),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalSessionInfoEditApprovalPolicy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CanonicalSessionInfoEditApprovalPolicy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalSessionInfoParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalSessionInfoParams {
    pub session_id: ::std::string::String,
}
///`CanonicalSessionListRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalSessionListRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub git_branch: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_active_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_reply: ::std::option::Option<::std::string::String>,
    pub message_count: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pinned: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub preview: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resolved_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub root_title: ::std::option::Option<::std::string::String>,
    pub running: bool,
    pub session_id: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub started_at: ::std::option::Option<f64>,
    pub title: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub workspace: ::std::option::Option<::std::string::String>,
}
///`CanonicalSessionRef`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalSessionRef {
    pub profile_id: ::std::string::String,
    pub session_id: ::std::string::String,
}
///`CanonicalShellExecParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalShellExecParams {
    pub command: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`CanonicalSnapshot`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalSnapshot {
    pub authority_epoch: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_messages: ::std::option::Option<::std::vec::Vec<TranscriptMessage>>,
    pub execution_generation: i64,
    pub info: CanonicalSnapshotInfo,
    pub last_sequence: i64,
    pub message_count: i64,
    pub messages: ::std::vec::Vec<TranscriptMessage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub messages_omitted: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub open_requests: ::std::option::Option<::std::vec::Vec<OpenRequestEntry>>,
    pub pending: ::std::vec::Vec<CanonicalPendingAdmission>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_connection: ::std::option::Option<ConnectionRequestPayload>,
    pub prompts: ::std::vec::Vec<CanonicalPendingPrompt>,
    pub replay_epoch: ::std::string::String,
    pub revision: i64,
    pub running: bool,
    pub session_id: ::std::string::String,
    pub stored_session_id: ::std::string::String,
    pub subscription_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub todo_state: ::std::option::Option<TodoState>,
}
///`CanonicalSnapshotInfo`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalSnapshotInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub api_mode: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub archived: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub client: ::std::option::Option<CanonicalClientLabel>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub config_warning: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_length: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credential_hint: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    pub desktop_protocol: CanonicalSnapshotInfoDesktopProtocol,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub edit_approval_policy: ::std::option::Option<
        CanonicalSnapshotInfoEditApprovalPolicy,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled_toolsets: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fast: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_active_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub launch_request: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub lazy: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mcp_servers: ::std::option::Option<::std::vec::Vec<McpServerStatus>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub project: ::std::option::Option<ProjectRef>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning_effort: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning_effort_wire: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub release_date: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub service_tier: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skills: ::std::option::Option<
        ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub system_prompt: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_availability: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_availability_warnings: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tools: ::std::option::Option<
        ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unknown_toolsets: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(default = "defaults::canonical_snapshot_info_update_behind")]
    pub update_behind: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub update_command: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<Usage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub version: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub yolo: ::std::option::Option<bool>,
}
///`CanonicalSnapshotInfoDesktopProtocol`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalSnapshotInfoDesktopProtocol {
    #[serde(rename = "hermes-gateway-v1")]
    HermesGatewayV1,
}
impl ::std::fmt::Display for CanonicalSnapshotInfoDesktopProtocol {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::HermesGatewayV1 => f.write_str("hermes-gateway-v1"),
        }
    }
}
impl ::std::str::FromStr for CanonicalSnapshotInfoDesktopProtocol {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "hermes-gateway-v1" => Ok(Self::HermesGatewayV1),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalSnapshotInfoDesktopProtocol {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CanonicalSnapshotInfoDesktopProtocol {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalSnapshotInfoEditApprovalPolicy`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalSnapshotInfoEditApprovalPolicy {
    #[serde(rename = "ask")]
    Ask,
    #[serde(rename = "workspace_session")]
    WorkspaceSession,
    #[serde(rename = "session")]
    Session,
}
impl ::std::fmt::Display for CanonicalSnapshotInfoEditApprovalPolicy {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ask => f.write_str("ask"),
            Self::WorkspaceSession => f.write_str("workspace_session"),
            Self::Session => f.write_str("session"),
        }
    }
}
impl ::std::str::FromStr for CanonicalSnapshotInfoEditApprovalPolicy {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ask" => Ok(Self::Ask),
            "workspace_session" => Ok(Self::WorkspaceSession),
            "session" => Ok(Self::Session),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalSnapshotInfoEditApprovalPolicy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CanonicalSnapshotInfoEditApprovalPolicy {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CanonicalSteerQueuedParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalSteerQueuedParams {
    pub admission_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`CanonicalSubmitParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalSubmitParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub api_text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub attachments: ::std::option::Option<::std::vec::Vec<CanonicalAttachment>>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub clarify_batch: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_kind: ::std::option::Option<CanonicalSubmitParamsDisplayKind>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub finite: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub input_id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub interrupted: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model_override: ::std::option::Option<CanonicalModelOverride>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub queued: bool,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub surface: ::std::option::Option<::std::string::String>,
    pub text: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title_preview: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_author: ::std::option::Option<CanonicalTurnAuthor>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub unattended: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub voice_context: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub voice_turn: bool,
}
///`CanonicalSubmitParamsDisplayKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CanonicalSubmitParamsDisplayKind {
    #[serde(rename = "hidden")]
    Hidden,
}
impl ::std::fmt::Display for CanonicalSubmitParamsDisplayKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Hidden => f.write_str("hidden"),
        }
    }
}
impl ::std::str::FromStr for CanonicalSubmitParamsDisplayKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "hidden" => Ok(Self::Hidden),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CanonicalSubmitParamsDisplayKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for CanonicalSubmitParamsDisplayKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``prompt.submit``: the admission receipt, or ``{voice_stopped: true}``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum CanonicalSubmitResult {
    AdmissionStatus(AdmissionStatus),
    CanonicalVoiceStopped(CanonicalVoiceStopped),
}
impl ::std::convert::From<AdmissionStatus> for CanonicalSubmitResult {
    fn from(value: AdmissionStatus) -> Self {
        Self::AdmissionStatus(value)
    }
}
impl ::std::convert::From<CanonicalVoiceStopped> for CanonicalSubmitResult {
    fn from(value: CanonicalVoiceStopped) -> Self {
        Self::CanonicalVoiceStopped(value)
    }
}
///`CanonicalTurnAuthor`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CanonicalTurnAuthor {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub is_bot: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub origin: ::std::option::Option<::std::string::String>,
}
/**A bare stop phrase typed while the session's voice chat is on: the chat ended, nothing was
admitted (TUI-26).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CanonicalVoiceStopped {
    pub voice_stopped: bool,
}
///`CapabilityEntry`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CapabilityEntry {
    #[serde(default = "defaults::default_bool::<true>")]
    pub enabled: bool,
    pub name: ::std::string::String,
}
///The desktop app a catalog plugin drives, from its ``hermes_platform`` declaration.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CatalogAppState {
    #[serde(rename = "present")]
    Present,
    #[serde(rename = "missing_app")]
    MissingApp,
    #[serde(rename = "app_not_running")]
    AppNotRunning,
    #[serde(rename = "unknown")]
    Unknown,
}
impl ::std::fmt::Display for CatalogAppState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Present => f.write_str("present"),
            Self::MissingApp => f.write_str("missing_app"),
            Self::AppNotRunning => f.write_str("app_not_running"),
            Self::Unknown => f.write_str("unknown"),
        }
    }
}
impl ::std::str::FromStr for CatalogAppState {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "present" => Ok(Self::Present),
            "missing_app" => Ok(Self::MissingApp),
            "app_not_running" => Ok(Self::AppNotRunning),
            "unknown" => Ok(Self::Unknown),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CatalogAppState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CatalogAppState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**The non-secret Advanced choices the user approved on a catalog row; a Try again after the
operation settled repeats them.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CatalogApproved {
    pub enable: bool,
    pub force: bool,
    #[serde(rename = "ref", skip_serializing_if = "::std::option::Option::is_none")]
    pub ref_: ::std::option::Option<::std::string::String>,
}
/**A named catalog plugin this OS runs. ``state`` is the pinned ``plugin.json`` app declaration judged
on this host; ``sentence`` names what is missing (empty when present or unknown); ``disclosure`` is the
catalog description's ``Disclosure:`` sentence (empty when it has none).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CatalogPluginPresence {
    pub disclosure: ::std::string::String,
    pub name: ::std::string::String,
    pub sentence: ::std::string::String,
    pub state: CatalogAppState,
    pub title: ::std::string::String,
}
///The catalog's security scan of the pinned commit; read-only on the card.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CatalogScan {
    pub status: CatalogScanStatus,
    pub summary: ::std::string::String,
}
///`CatalogScanStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CatalogScanStatus {
    #[serde(rename = "passed")]
    Passed,
    #[serde(rename = "warnings")]
    Warnings,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::fmt::Display for CatalogScanStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Passed => f.write_str("passed"),
            Self::Warnings => f.write_str("warnings"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for CatalogScanStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "passed" => Ok(Self::Passed),
            "warnings" => Ok(Self::Warnings),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CatalogScanStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CatalogScanStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///An MCP server an installed plugin brought that did not connect, with the raw reason.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CatalogServerError {
    pub error: ::std::string::String,
    pub name: ::std::string::String,
}
///`CatalogTier`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CatalogTier {
    #[serde(rename = "official")]
    Official,
    #[serde(rename = "verified")]
    Verified,
    #[serde(rename = "community")]
    Community,
}
impl ::std::fmt::Display for CatalogTier {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Official => f.write_str("official"),
            Self::Verified => f.write_str("verified"),
            Self::Community => f.write_str("community"),
        }
    }
}
impl ::std::str::FromStr for CatalogTier {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "official" => Ok(Self::Official),
            "verified" => Ok(Self::Verified),
            "community" => Ok(Self::Community),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CatalogTier {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CatalogTier {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``change_watcher._CHANGE_WATCHES`` payload fn — ``{}`` for every watch except pet.changed.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ChangeSignalPayload(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for ChangeSignalPayload {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<ChangeSignalPayload>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: ChangeSignalPayload) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for ChangeSignalPayload {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`ClarifyLockParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClarifyLockParams {
    #[serde(default = "defaults::clarify_lock_params_answer")]
    pub answer: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub question_id: ::std::string::String,
    pub request_id: ::std::string::String,
}
/**``remaining`` lists the qids still unanswered; the lock that empties it resolves the request.
``expired``: the wait already ended (timeout / cancel) — not an error.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClarifyLockResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub remaining: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    pub status: ClarifyLockStatus,
}
///`ClarifyLockStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ClarifyLockStatus {
    #[serde(rename = "ok")]
    Ok,
    #[serde(rename = "expired")]
    Expired,
}
impl ::std::fmt::Display for ClarifyLockStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ok => f.write_str("ok"),
            Self::Expired => f.write_str("expired"),
        }
    }
}
impl ::std::str::FromStr for ClarifyLockStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ok" => Ok(Self::Ok),
            "expired" => Ok(Self::Expired),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ClarifyLockStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClarifyLockStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ClarifyQuestion`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClarifyQuestion {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub choices: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub multi_select: bool,
    pub qid: ::std::string::String,
    pub question: ::std::string::String,
}
///``answers`` rides only on a reconnect replay (locks the server already accepted; null = skipped).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClarifyRequestParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub answers: ::std::option::Option<
        ::std::collections::HashMap<
            ::std::string::String,
            ::std::option::Option<::std::string::String>,
        >,
    >,
    pub questions: ::std::vec::Vec<ClarifyQuestion>,
    pub session_id: ::std::string::String,
}
///`ClarifyRespondParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClarifyRespondParams {
    pub answer: ::std::string::String,
    pub execution_generation: i64,
    pub prompt_id: ::std::string::String,
    pub session_id: ::std::string::String,
}
/**``{answers}`` for the whole set (early locks go through the ``clarify.lock`` RPC); a response
without ``answers`` is cancel-all. ``outcome`` (optional): how the viewer's own panel ended, as
main's classic CLI reports it (``timed_out`` keeps the answers locked before its deadline).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ClarifyResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub answers: ::std::option::Option<
        ::std::collections::HashMap<
            ::std::string::String,
            ::std::option::Option<::std::string::String>,
        >,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub outcome: ::std::option::Option<ClarifyResultOutcome>,
}
///`ClarifyResultOutcome`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ClarifyResultOutcome {
    #[serde(rename = "submitted")]
    Submitted,
    #[serde(rename = "timed_out")]
    TimedOut,
    #[serde(rename = "cancelled")]
    Cancelled,
}
impl ::std::fmt::Display for ClarifyResultOutcome {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Submitted => f.write_str("submitted"),
            Self::TimedOut => f.write_str("timed_out"),
            Self::Cancelled => f.write_str("cancelled"),
        }
    }
}
impl ::std::str::FromStr for ClarifyResultOutcome {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "submitted" => Ok(Self::Submitted),
            "timed_out" => Ok(Self::TimedOut),
            "cancelled" => Ok(Self::Cancelled),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ClarifyResultOutcome {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClarifyResultOutcome {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CliExecParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CliExecParams {
    pub argv: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timeout: ::std::option::Option<i64>,
}
///`CliExecResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CliExecResult {
    pub blocked: bool,
    pub code: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hint: ::std::option::Option<::std::string::String>,
    pub output: ::std::string::String,
}
///`ClientActivityParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClientActivityParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub away: bool,
    pub basis: ClientActivityParamsBasis,
    #[serde(default = "defaults::default_bool::<true>")]
    pub can_alert: bool,
    pub idle_seconds: f64,
    pub sessions: ::std::vec::Vec<ClientActivityParamsSessionsItem>,
}
///`ClientActivityParamsBasis`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ClientActivityParamsBasis {
    #[serde(rename = "system")]
    System,
    #[serde(rename = "page")]
    Page,
}
impl ::std::fmt::Display for ClientActivityParamsBasis {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::System => f.write_str("system"),
            Self::Page => f.write_str("page"),
        }
    }
}
impl ::std::str::FromStr for ClientActivityParamsBasis {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "system" => Ok(Self::System),
            "page" => Ok(Self::Page),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ClientActivityParamsBasis {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ClientActivityParamsBasis {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ClientActivityParamsSessionsItem`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ClientActivityParamsSessionsItem(::std::string::String);
impl ::std::ops::Deref for ClientActivityParamsSessionsItem {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ClientActivityParamsSessionsItem> for ::std::string::String {
    fn from(value: ClientActivityParamsSessionsItem) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ClientActivityParamsSessionsItem {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ClientActivityParamsSessionsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() > 256usize {
            return Err("longer than 256 characters".into());
        }
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ClientActivityParamsSessionsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ClientActivityParamsSessionsItem {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ClientCapabilitiesParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ClientCapabilitiesParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub client: ::std::option::Option<CanonicalClientIdentity>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub desktop_local: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub server_requests: bool,
}
///`ClientCapabilitiesResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClientCapabilitiesResult {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub canonical_clarify_batch: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub client_activity: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub declines_not_shown: bool,
    pub server_requests: ::std::vec::Vec<::std::string::String>,
}
///`ClipboardPasteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ClipboardPasteParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`CommandCatalogMeta`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CommandCatalogMeta {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub argument_mode: ::std::option::Option<ArgumentMode>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub desktop: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub desktop_subcommands: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
}
///`CommandCategory`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CommandCategory {
    pub name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub pairs: ::std::vec::Vec<::std::vec::Vec<::std::string::String>>,
}
///`CommandDispatchParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CommandDispatchParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub arg: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
/**One structured directive: ``exec``/``plugin`` carry ``output``; ``alias`` a ``target``;
``send``/``prefill``/``skill`` a ``message`` (UIs render ``display``, never ``message``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CommandDispatchResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub notice: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub output: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target: ::std::option::Option<::std::string::String>,
    #[serde(rename = "type")]
    pub type_: DispatchType,
}
///`CommandObserveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CommandObserveParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub arg: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`CommandObserveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CommandObserveResult {
    pub queued: bool,
}
///`CommandResolveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CommandResolveParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`CommandResolveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CommandResolveResult {
    pub canonical: ::std::string::String,
    pub category: ::std::string::String,
    pub description: ::std::string::String,
}
///`CommandsCatalogParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CommandsCatalogParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///`CommandsCatalogResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CommandsCatalogResult {
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub canon: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub categories: ::std::vec::Vec<CommandCategory>,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub commands: ::std::collections::HashMap<::std::string::String, CommandCatalogMeta>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub pairs: ::std::vec::Vec<::std::vec::Vec<::std::string::String>>,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub plugin_commands: ::std::collections::HashMap<
        ::std::string::String,
        ::std::string::String,
    >,
    #[serde(default)]
    pub plugin_discovery_error: ::std::string::String,
    #[serde(default)]
    pub skill_count: i64,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub skills: ::std::collections::HashMap<::std::string::String, SkillCatalogEntry>,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub sub: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(default)]
    pub warning: ::std::string::String,
}
/**``word`` is the token under the cursor (``@`` prefix = context reference); ``cwd`` /
``session_id`` pick the directory the listing resolves against.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CompletePathParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub word: ::std::option::Option<::std::string::String>,
}
/**``session_id`` binds skill completions to that session's profile and workspace (project skills);
``profile`` scopes a session-less request (a new-chat draft).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CompleteSlashParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
}
///``replace_from`` is the column the accepted item replaces from.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CompleteSlashResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub items: ::std::vec::Vec<CompletionItem>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub replace_from: ::std::option::Option<i64>,
}
///One popover row; ``kind`` rides only on slash completions (command vs skill).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CompletionItem {
    #[serde(default)]
    pub display: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub meta: ::std::string::String,
    pub text: ::std::string::String,
}
///`CompletionItemsResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CompletionItemsResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub items: ::std::vec::Vec<CompletionItem>,
}
///``agent.manual_compression_feedback.summarize_manual_compression``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct CompressionSummary {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub aborted: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fallback_used: ::std::option::Option<bool>,
    #[serde(default)]
    pub headline: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub noop: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub note: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub refused_would_grow: ::std::option::Option<bool>,
    #[serde(default)]
    pub token_line: ::std::string::String,
}
/**``key`` selects one getter from ``_CONFIG_GETTERS``; ``cwd`` feeds the ``project`` getter,
``session_id`` lets ``reasoning`` / ``fast`` answer with the session's live pin.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConfigGetParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    pub key: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
/**Union of every getter's payload: ``value`` for the simple words, ``config`` for ``full``,
``mtime`` / ``mcp_rev`` for the poller, ``model`` / ``provider`` / ``providers`` for ``provider``,
``home`` / ``display`` for ``profile``, ``cwd`` / ``branch`` for ``project``, ``prompt``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ConfigGetResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub config: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub home: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mcp_rev: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mtime: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub providers: ::std::option::Option<::std::vec::Vec<ConfigProviderRef>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_progress: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub value: ::std::option::Option<::std::string::String>,
}
///``hermes_cli/models.py::list_available_providers`` row.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConfigProviderRef {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub aliases: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub authenticated: bool,
    pub id: ::std::string::String,
    pub label: ::std::string::String,
}
///`ConfigSection`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConfigSection {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub rows: ::std::vec::Vec<::std::vec::Vec<::std::string::String>>,
    pub title: ::std::string::String,
}
/**``key`` picks the setter (``_CONFIG_SETTERS``, ``details_mode.<section>``, display toggles);
``value`` is the raw word/string the setter normalises (falsy non-strings are reported back in
the error). ``scope`` applies to ``yolo`` / ``reasoning``; ``confirm_expensive_model`` to ``model``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConfigSetParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub confirm_expensive_model: bool,
    pub key: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scope: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::config_set_params_value")]
    pub value: ::serde_json::Value,
}
/**``{key, value}`` plus the setter's extras: model switches add ``warning`` /
``confirm_required`` / ``confirm_message`` / ``scope`` / ``deferred``; ``focus`` adds
``tool_progress``; ``cwd`` adds ``cwd`` / ``branch``; ``personality`` adds ``history_reset`` /
``info``; ``yolo`` reports its ``scope``. ``value`` is a bool only for the display toggles.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConfigSetResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm_message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm_required: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub deferred: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub history_reset: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub info: ::std::option::Option<SessionLiveInfo>,
    pub key: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scope: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_progress: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::config_set_result_value")]
    pub value: ConfigSetResultValue,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub warning: ::std::option::Option<::std::string::String>,
}
///`ConfigSetResultValue`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConfigSetResultValue {
    String(::std::string::String),
    Boolean(bool),
    Null,
}
impl ::std::default::Default for ConfigSetResultValue {
    fn default() -> Self {
        ConfigSetResultValue::Null
    }
}
impl ::std::convert::From<bool> for ConfigSetResultValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ConfigShowParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ConfigShowParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ConfigShowResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ConfigShowResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub sections: ::std::vec::Vec<ConfigSection>,
}
///``tools/connectors/contract.py::Actor``.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectionActor {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "backend_watcher")]
    BackendWatcher,
    #[serde(rename = "clock")]
    Clock,
}
impl ::std::fmt::Display for ConnectionActor {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::User => f.write_str("user"),
            Self::BackendWatcher => f.write_str("backend_watcher"),
            Self::Clock => f.write_str("clock"),
        }
    }
}
impl ::std::str::FromStr for ConnectionActor {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "user" => Ok(Self::User),
            "backend_watcher" => Ok(Self::BackendWatcher),
            "clock" => Ok(Self::Clock),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectionActor {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectionActor {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**The card's answer: per-target outcomes and an optional Continue
(``settled_by: "continue"``). Settlement is derived from target states afterwards.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ConnectionAnswer {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub said: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub settled_by: ::std::option::Option<ConnectionSettleReason>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub targets: ::std::vec::Vec<ConnectionAnswerTarget>,
}
///What the card says about one row: ``tools/connectors/mcp.py::apply_answer``.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectionAnswerStatus {
    #[serde(rename = "approved")]
    Approved,
    #[serde(rename = "skipped")]
    Skipped,
}
impl ::std::fmt::Display for ConnectionAnswerStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Approved => f.write_str("approved"),
            Self::Skipped => f.write_str("skipped"),
        }
    }
}
impl ::std::str::FromStr for ConnectionAnswerStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "approved" => Ok(Self::Approved),
            "skipped" => Ok(Self::Skipped),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectionAnswerStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectionAnswerStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**One row's answer from the card. ``env`` carries the credential values an install asked for
through ``required_env``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionAnswerTarget {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub detail: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub env: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    >,
    pub name: ::std::string::String,
    pub status: ConnectionAnswerStatus,
}
///``manage_connections`` action ``display``: the directory card, with these slugs pinned as Suggested.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionDisplay {
    pub suggested: ::std::vec::Vec<::std::string::String>,
}
///`ConnectionOperationParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionOperationParams {
    pub op_id: ::std::string::String,
    pub owner: ConnectionOperationParamsOwner,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ConnectionOperationParamsOwner`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConnectionOperationParamsOwner {
    SessionOwner(SessionOwner),
    AccountOwner(AccountOwner),
}
impl ::std::convert::From<SessionOwner> for ConnectionOperationParamsOwner {
    fn from(value: SessionOwner) -> Self {
        Self::SessionOwner(value)
    }
}
impl ::std::convert::From<AccountOwner> for ConnectionOperationParamsOwner {
    fn from(value: AccountOwner) -> Self {
        Self::AccountOwner(value)
    }
}
///``methods_connectors._operation_view``: the operation's full snapshot.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionOperationStatus {
    pub deadline_at: f64,
    pub op_id: ::std::string::String,
    pub seq: i64,
    pub settled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub settled_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub settled_by: ::std::option::Option<ConnectionSettleReason>,
    pub targets: ::std::vec::Vec<ConnectionOperationTarget>,
}
/**``Target.snapshot``: the link minted up front rides here, never in the model result. ``extra``
keys a leg records (``tools``, ``hint``) are typed here as they appear.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionOperationTarget {
    pub action: ConnectionTargetAction,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub alias: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub already_installed: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub app_state: ::std::option::Option<CatalogAppState>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub approved: ::std::option::Option<CatalogApproved>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub attempt: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub connect_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub connection_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub detail: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub discovery_error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub has_desktop_half: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hint: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub instructions: ::std::option::Option<::std::string::String>,
    pub kind: ConnectionTargetKind,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub launch: ::std::option::Option<ConnectionTargetLaunch>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub missing_env: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phase: ::std::option::Option<InstallPhase>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub platforms: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub repo: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub required_env: ::std::option::Option<::std::vec::Vec<ConnectionTargetEnvField>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub requires_hermes: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resolved: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scan: ::std::option::Option<CatalogScan>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub server_errors: ::std::option::Option<::std::vec::Vec<CatalogServerError>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub sha: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skill: ::std::option::Option<::std::string::String>,
    pub state: ConnectionTargetState,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subdir: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target_profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tier: ::std::option::Option<CatalogTier>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tools: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub upstream_repo: ::std::option::Option<::std::string::String>,
}
/**``ConnectionOperation.request_payload``: opens the card; also the ``pending_connection`` resume
snapshot so a client that missed the event restores the card with the server's deadline.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionRequestPayload {
    pub deadline_at: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<ConnectionDisplay>,
    pub op_id: ::std::string::String,
    pub seq: i64,
    pub targets: ::std::vec::Vec<ConnectionOperationTarget>,
    pub timeout_seconds: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_call_id: ::std::option::Option<::std::string::String>,
}
///`ConnectionRespondParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionRespondParams {
    pub op_id: ::std::string::String,
    pub owner: ConnectionRespondParamsOwner,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub result: ConnectionAnswer,
}
///`ConnectionRespondParamsOwner`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConnectionRespondParamsOwner {
    SessionOwner(SessionOwner),
    AccountOwner(AccountOwner),
}
impl ::std::convert::From<SessionOwner> for ConnectionRespondParamsOwner {
    fn from(value: SessionOwner) -> Self {
        Self::SessionOwner(value)
    }
}
impl ::std::convert::From<AccountOwner> for ConnectionRespondParamsOwner {
    fn from(value: AccountOwner) -> Self {
        Self::AccountOwner(value)
    }
}
///`ConnectionRespondResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionRespondResult {
    pub settled: bool,
    pub status: ConnectionRespondResultStatus,
}
///`ConnectionRespondResultStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectionRespondResultStatus {
    #[serde(rename = "ok")]
    Ok,
}
impl ::std::fmt::Display for ConnectionRespondResultStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ok => f.write_str("ok"),
        }
    }
}
impl ::std::str::FromStr for ConnectionRespondResultStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ok" => Ok(Self::Ok),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectionRespondResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectionRespondResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``tools/connectors/contract.py::SettleReason``.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectionSettleReason {
    #[serde(rename = "all_resolved")]
    AllResolved,
    #[serde(rename = "continue")]
    Continue,
    #[serde(rename = "deadline")]
    Deadline,
    #[serde(rename = "interrupt")]
    Interrupt,
}
impl ::std::fmt::Display for ConnectionSettleReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::AllResolved => f.write_str("all_resolved"),
            Self::Continue => f.write_str("continue"),
            Self::Deadline => f.write_str("deadline"),
            Self::Interrupt => f.write_str("interrupt"),
        }
    }
}
impl ::std::str::FromStr for ConnectionSettleReason {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "all_resolved" => Ok(Self::AllResolved),
            "continue" => Ok(Self::Continue),
            "deadline" => Ok(Self::Deadline),
            "interrupt" => Ok(Self::Interrupt),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectionSettleReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectionSettleReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectionTargetAction`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectionTargetAction {
    #[serde(rename = "authorize")]
    Authorize,
    #[serde(rename = "connect")]
    Connect,
    #[serde(rename = "enable")]
    Enable,
    #[serde(rename = "install")]
    Install,
    #[serde(rename = "reconnect")]
    Reconnect,
}
impl ::std::fmt::Display for ConnectionTargetAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Authorize => f.write_str("authorize"),
            Self::Connect => f.write_str("connect"),
            Self::Enable => f.write_str("enable"),
            Self::Install => f.write_str("install"),
            Self::Reconnect => f.write_str("reconnect"),
        }
    }
}
impl ::std::str::FromStr for ConnectionTargetAction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "authorize" => Ok(Self::Authorize),
            "connect" => Ok(Self::Connect),
            "enable" => Ok(Self::Enable),
            "install" => Ok(Self::Install),
            "reconnect" => Ok(Self::Reconnect),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectionTargetAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectionTargetAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**One credential an MCP install still needs; the card renders a field per entry and sends the
values back with the approval.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionTargetEnvField {
    pub default: ::std::string::String,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt: ::std::option::Option<::std::string::String>,
    pub required: bool,
    pub secret: bool,
}
///`ConnectionTargetKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectionTargetKind {
    #[serde(rename = "connector")]
    Connector,
    #[serde(rename = "mcp")]
    Mcp,
    #[serde(rename = "plugin")]
    Plugin,
    #[serde(rename = "skill")]
    Skill,
}
impl ::std::fmt::Display for ConnectionTargetKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Connector => f.write_str("connector"),
            Self::Mcp => f.write_str("mcp"),
            Self::Plugin => f.write_str("plugin"),
            Self::Skill => f.write_str("skill"),
        }
    }
}
impl ::std::str::FromStr for ConnectionTargetKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "connector" => Ok(Self::Connector),
            "mcp" => Ok(Self::Mcp),
            "plugin" => Ok(Self::Plugin),
            "skill" => Ok(Self::Skill),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectionTargetKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectionTargetKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**What an MCP row will run (``stdio`` command line) or contact (``remote`` URL); scrubbed
display text, never env values or headers.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionTargetLaunch {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub env: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    pub kind: ConnectionTargetLaunchKind,
    pub target: ::std::string::String,
}
///`ConnectionTargetLaunchKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectionTargetLaunchKind {
    #[serde(rename = "remote")]
    Remote,
    #[serde(rename = "stdio")]
    Stdio,
}
impl ::std::fmt::Display for ConnectionTargetLaunchKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Remote => f.write_str("remote"),
            Self::Stdio => f.write_str("stdio"),
        }
    }
}
impl ::std::str::FromStr for ConnectionTargetLaunchKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "remote" => Ok(Self::Remote),
            "stdio" => Ok(Self::Stdio),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectionTargetLaunchKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectionTargetLaunchKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``tools/connectors/contract.py::TargetState``.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectionTargetState {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "initiated")]
    Initiated,
    #[serde(rename = "connected")]
    Connected,
    #[serde(rename = "skipped")]
    Skipped,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "not_connected")]
    NotConnected,
}
impl ::std::fmt::Display for ConnectionTargetState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pending => f.write_str("pending"),
            Self::Initiated => f.write_str("initiated"),
            Self::Connected => f.write_str("connected"),
            Self::Skipped => f.write_str("skipped"),
            Self::Failed => f.write_str("failed"),
            Self::Expired => f.write_str("expired"),
            Self::NotConnected => f.write_str("not_connected"),
        }
    }
}
impl ::std::str::FromStr for ConnectionTargetState {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pending" => Ok(Self::Pending),
            "initiated" => Ok(Self::Initiated),
            "connected" => Ok(Self::Connected),
            "skipped" => Ok(Self::Skipped),
            "failed" => Ok(Self::Failed),
            "expired" => Ok(Self::Expired),
            "not_connected" => Ok(Self::NotConnected),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectionTargetState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectionTargetState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``methods_connectors._connection_update``: one target transition (``target``/``from``/``to``/
``actor``) or the settlement (none of those), with the full snapshot.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionUpdatePayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actor: ::std::option::Option<ConnectionActor>,
    pub deadline_at: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub detail: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub from: ::std::option::Option<ConnectionTargetState>,
    pub op_id: ::std::string::String,
    pub owner: ConnectionUpdatePayloadOwner,
    pub seq: i64,
    pub settled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub settled_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub settled_by: ::std::option::Option<ConnectionSettleReason>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target: ::std::option::Option<::std::string::String>,
    pub targets: ::std::vec::Vec<ConnectionOperationTarget>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub to: ::std::option::Option<ConnectionTargetState>,
}
///`ConnectionUpdatePayloadOwner`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConnectionUpdatePayloadOwner {
    SessionOwner(SessionOwner),
    AccountOwner(AccountOwner),
}
impl ::std::convert::From<SessionOwner> for ConnectionUpdatePayloadOwner {
    fn from(value: SessionOwner) -> Self {
        Self::SessionOwner(value)
    }
}
impl ::std::convert::From<AccountOwner> for ConnectionUpdatePayloadOwner {
    fn from(value: AccountOwner) -> Self {
        Self::AccountOwner(value)
    }
}
///`ConnectionWakeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectionWakeResult {
    pub status: ConnectionWakeResultStatus,
}
///`ConnectionWakeResultStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectionWakeResultStatus {
    #[serde(rename = "ok")]
    Ok,
}
impl ::std::fmt::Display for ConnectionWakeResultStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ok => f.write_str("ok"),
        }
    }
}
impl ::std::str::FromStr for ConnectionWakeResultStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ok" => Ok(Self::Ok),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectionWakeResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectionWakeResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorAccountRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorAccountRow {
    pub active: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub alias: ::std::option::Option<::std::string::String>,
    pub connection_id: ::std::string::String,
    pub connector: ::std::string::String,
    pub created_at: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub disabled: bool,
    pub label: ::std::string::String,
    pub status: ConnectorAccountStatus,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status_reason: ::std::option::Option<::std::string::String>,
    pub updated_at: ::std::string::String,
}
///`ConnectorAccountStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorAccountStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "revoked")]
    Revoked,
    #[serde(rename = "inactive")]
    Inactive,
}
impl ::std::fmt::Display for ConnectorAccountStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pending => f.write_str("pending"),
            Self::Active => f.write_str("active"),
            Self::Failed => f.write_str("failed"),
            Self::Expired => f.write_str("expired"),
            Self::Revoked => f.write_str("revoked"),
            Self::Inactive => f.write_str("inactive"),
        }
    }
}
impl ::std::str::FromStr for ConnectorAccountStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pending" => Ok(Self::Pending),
            "active" => Ok(Self::Active),
            "failed" => Ok(Self::Failed),
            "expired" => Ok(Self::Expired),
            "revoked" => Ok(Self::Revoked),
            "inactive" => Ok(Self::Inactive),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorAccountStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorAccountStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorAccountsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ConnectorAccountsParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub connector: ::std::option::Option<ConnectorAccountsParamsConnector>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ConnectorAccountsParamsConnector`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ConnectorAccountsParamsConnector(::std::string::String);
impl ::std::ops::Deref for ConnectorAccountsParamsConnector {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ConnectorAccountsParamsConnector> for ::std::string::String {
    fn from(value: ConnectorAccountsParamsConnector) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorAccountsParamsConnector {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorAccountsParamsConnector {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(||
        { ::regress::Regex::with_flags("^[a-z0-9][a-z0-9_-]*$", "u").unwrap() });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[a-z0-9][a-z0-9_-]*$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorAccountsParamsConnector {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorAccountsParamsConnector {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ConnectorAccountsRemoveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorAccountsRemoveParams {
    pub connection_id: ConnectorAccountsRemoveParamsConnectionId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ConnectorAccountsRemoveParamsConnectionId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ConnectorAccountsRemoveParamsConnectionId(::std::string::String);
impl ::std::ops::Deref for ConnectorAccountsRemoveParamsConnectionId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ConnectorAccountsRemoveParamsConnectionId>
for ::std::string::String {
    fn from(value: ConnectorAccountsRemoveParamsConnectionId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorAccountsRemoveParamsConnectionId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorAccountsRemoveParamsConnectionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorAccountsRemoveParamsConnectionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorAccountsRemoveParamsConnectionId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ConnectorAccountsRemoveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorAccountsRemoveResult {
    pub connection_id: ::std::string::String,
    pub connector: ::std::string::String,
    pub status: ConnectorAccountsRemoveResultStatus,
}
///`ConnectorAccountsRemoveResultStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorAccountsRemoveResultStatus {
    #[serde(rename = "removed")]
    Removed,
}
impl ::std::fmt::Display for ConnectorAccountsRemoveResultStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Removed => f.write_str("removed"),
        }
    }
}
impl ::std::str::FromStr for ConnectorAccountsRemoveResultStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "removed" => Ok(Self::Removed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorAccountsRemoveResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorAccountsRemoveResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorAccountsRenameParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorAccountsRenameParams {
    pub alias: ConnectorAccountsRenameParamsAlias,
    pub connection_id: ConnectorAccountsRenameParamsConnectionId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ConnectorAccountsRenameParamsAlias`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ConnectorAccountsRenameParamsAlias(::std::string::String);
impl ::std::ops::Deref for ConnectorAccountsRenameParamsAlias {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ConnectorAccountsRenameParamsAlias> for ::std::string::String {
    fn from(value: ConnectorAccountsRenameParamsAlias) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorAccountsRenameParamsAlias {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorAccountsRenameParamsAlias {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(||
        { ::regress::Regex::with_flags("^[a-z0-9][a-z0-9-]{0,31}$", "u").unwrap() });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[a-z0-9][a-z0-9-]{0,31}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorAccountsRenameParamsAlias {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorAccountsRenameParamsAlias {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ConnectorAccountsRenameParamsConnectionId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ConnectorAccountsRenameParamsConnectionId(::std::string::String);
impl ::std::ops::Deref for ConnectorAccountsRenameParamsConnectionId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ConnectorAccountsRenameParamsConnectionId>
for ::std::string::String {
    fn from(value: ConnectorAccountsRenameParamsConnectionId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorAccountsRenameParamsConnectionId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorAccountsRenameParamsConnectionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorAccountsRenameParamsConnectionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorAccountsRenameParamsConnectionId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ConnectorAccountsResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorAccountsResult {
    pub accounts: ::std::vec::Vec<ConnectorAccountRow>,
}
///`ConnectorCatalogRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorCatalogRow {
    pub category: ::std::string::String,
    pub description: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub logo_url: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    pub slug: ::std::string::String,
}
///`ConnectorChange`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorChange {
    pub connector: ::std::string::String,
    pub enabled: bool,
    #[serde(rename = "type")]
    pub type_: ConnectorChangeType,
}
///`ConnectorChangeType`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorChangeType {
    #[serde(rename = "connector")]
    Connector,
}
impl ::std::fmt::Display for ConnectorChangeType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Connector => f.write_str("connector"),
        }
    }
}
impl ::std::str::FromStr for ConnectorChangeType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "connector" => Ok(Self::Connector),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorChangeType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorChangeType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorErrorReason`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorErrorReason {
    #[serde(rename = "INVALID_PARAMS")]
    InvalidParams,
    #[serde(rename = "NOT_OWNER")]
    NotOwner,
    #[serde(rename = "UNSUPPORTED_RUNTIME")]
    UnsupportedRuntime,
    #[serde(rename = "CONNECTOR_REQUEST_FAILED")]
    ConnectorRequestFailed,
    #[serde(rename = "INVALID_CONNECTOR_RESPONSE")]
    InvalidConnectorResponse,
    #[serde(rename = "UNKNOWN_TARGET")]
    UnknownTarget,
    #[serde(rename = "LINK_STILL_VALID")]
    LinkStillValid,
    #[serde(rename = "REISSUE_REFUSED")]
    ReissueRefused,
    #[serde(rename = "UNKNOWN_OPERATION")]
    UnknownOperation,
    #[serde(rename = "INVALID_ANSWER")]
    InvalidAnswer,
    #[serde(rename = "NEEDS_NOUS_AUTH")]
    NeedsNousAuth,
    #[serde(rename = "CONNECTOR_NOT_FOUND")]
    ConnectorNotFound,
    #[serde(rename = "TOOLS_UNAVAILABLE")]
    ToolsUnavailable,
    #[serde(rename = "CONNECTORS_UNAVAILABLE")]
    ConnectorsUnavailable,
    #[serde(rename = "CATALOG_UNAVAILABLE")]
    CatalogUnavailable,
    #[serde(rename = "ACCOUNTS_UNAVAILABLE")]
    AccountsUnavailable,
    #[serde(rename = "CONNECTION_NOT_FOUND")]
    ConnectionNotFound,
    #[serde(rename = "POLICY_UNAVAILABLE")]
    PolicyUnavailable,
    #[serde(rename = "POLICY_CONFLICT")]
    PolicyConflict,
    #[serde(rename = "FORBIDDEN_SCOPE")]
    ForbiddenScope,
    #[serde(rename = "ORG_REQUIRED")]
    OrgRequired,
    #[serde(rename = "ORG_ACCESS_DENIED")]
    OrgAccessDenied,
    #[serde(rename = "INVALID_POLICY")]
    InvalidPolicy,
    #[serde(rename = "ALIAS_TAKEN")]
    AliasTaken,
}
impl ::std::fmt::Display for ConnectorErrorReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::InvalidParams => f.write_str("INVALID_PARAMS"),
            Self::NotOwner => f.write_str("NOT_OWNER"),
            Self::UnsupportedRuntime => f.write_str("UNSUPPORTED_RUNTIME"),
            Self::ConnectorRequestFailed => f.write_str("CONNECTOR_REQUEST_FAILED"),
            Self::InvalidConnectorResponse => f.write_str("INVALID_CONNECTOR_RESPONSE"),
            Self::UnknownTarget => f.write_str("UNKNOWN_TARGET"),
            Self::LinkStillValid => f.write_str("LINK_STILL_VALID"),
            Self::ReissueRefused => f.write_str("REISSUE_REFUSED"),
            Self::UnknownOperation => f.write_str("UNKNOWN_OPERATION"),
            Self::InvalidAnswer => f.write_str("INVALID_ANSWER"),
            Self::NeedsNousAuth => f.write_str("NEEDS_NOUS_AUTH"),
            Self::ConnectorNotFound => f.write_str("CONNECTOR_NOT_FOUND"),
            Self::ToolsUnavailable => f.write_str("TOOLS_UNAVAILABLE"),
            Self::ConnectorsUnavailable => f.write_str("CONNECTORS_UNAVAILABLE"),
            Self::CatalogUnavailable => f.write_str("CATALOG_UNAVAILABLE"),
            Self::AccountsUnavailable => f.write_str("ACCOUNTS_UNAVAILABLE"),
            Self::ConnectionNotFound => f.write_str("CONNECTION_NOT_FOUND"),
            Self::PolicyUnavailable => f.write_str("POLICY_UNAVAILABLE"),
            Self::PolicyConflict => f.write_str("POLICY_CONFLICT"),
            Self::ForbiddenScope => f.write_str("FORBIDDEN_SCOPE"),
            Self::OrgRequired => f.write_str("ORG_REQUIRED"),
            Self::OrgAccessDenied => f.write_str("ORG_ACCESS_DENIED"),
            Self::InvalidPolicy => f.write_str("INVALID_POLICY"),
            Self::AliasTaken => f.write_str("ALIAS_TAKEN"),
        }
    }
}
impl ::std::str::FromStr for ConnectorErrorReason {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "INVALID_PARAMS" => Ok(Self::InvalidParams),
            "NOT_OWNER" => Ok(Self::NotOwner),
            "UNSUPPORTED_RUNTIME" => Ok(Self::UnsupportedRuntime),
            "CONNECTOR_REQUEST_FAILED" => Ok(Self::ConnectorRequestFailed),
            "INVALID_CONNECTOR_RESPONSE" => Ok(Self::InvalidConnectorResponse),
            "UNKNOWN_TARGET" => Ok(Self::UnknownTarget),
            "LINK_STILL_VALID" => Ok(Self::LinkStillValid),
            "REISSUE_REFUSED" => Ok(Self::ReissueRefused),
            "UNKNOWN_OPERATION" => Ok(Self::UnknownOperation),
            "INVALID_ANSWER" => Ok(Self::InvalidAnswer),
            "NEEDS_NOUS_AUTH" => Ok(Self::NeedsNousAuth),
            "CONNECTOR_NOT_FOUND" => Ok(Self::ConnectorNotFound),
            "TOOLS_UNAVAILABLE" => Ok(Self::ToolsUnavailable),
            "CONNECTORS_UNAVAILABLE" => Ok(Self::ConnectorsUnavailable),
            "CATALOG_UNAVAILABLE" => Ok(Self::CatalogUnavailable),
            "ACCOUNTS_UNAVAILABLE" => Ok(Self::AccountsUnavailable),
            "CONNECTION_NOT_FOUND" => Ok(Self::ConnectionNotFound),
            "POLICY_UNAVAILABLE" => Ok(Self::PolicyUnavailable),
            "POLICY_CONFLICT" => Ok(Self::PolicyConflict),
            "FORBIDDEN_SCOPE" => Ok(Self::ForbiddenScope),
            "ORG_REQUIRED" => Ok(Self::OrgRequired),
            "ORG_ACCESS_DENIED" => Ok(Self::OrgAccessDenied),
            "INVALID_POLICY" => Ok(Self::InvalidPolicy),
            "ALIAS_TAKEN" => Ok(Self::AliasTaken),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorErrorReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorErrorReason {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorPolicyAllowBody`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyAllowBody {
    pub connectors: ::std::vec::Vec<::std::string::String>,
    pub mode: ConnectorPolicyAllowBodyMode,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tags: ::std::option::Option<ConnectorPolicyTags>,
    pub tools: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
}
///`ConnectorPolicyAllowBodyMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorPolicyAllowBodyMode {
    #[serde(rename = "allow")]
    Allow,
}
impl ::std::fmt::Display for ConnectorPolicyAllowBodyMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Allow => f.write_str("allow"),
        }
    }
}
impl ::std::str::FromStr for ConnectorPolicyAllowBodyMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "allow" => Ok(Self::Allow),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicyAllowBodyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorPolicyAllowBodyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorPolicyDenyAllBody`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyDenyAllBody {
    pub mode: ConnectorPolicyDenyAllBodyMode,
}
///`ConnectorPolicyDenyAllBodyMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorPolicyDenyAllBodyMode {
    #[serde(rename = "deny-all")]
    DenyAll,
}
impl ::std::fmt::Display for ConnectorPolicyDenyAllBodyMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::DenyAll => f.write_str("deny-all"),
        }
    }
}
impl ::std::str::FromStr for ConnectorPolicyDenyAllBodyMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "deny-all" => Ok(Self::DenyAll),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicyDenyAllBodyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorPolicyDenyAllBodyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorPolicyDenyBody`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyDenyBody {
    pub disabled_connectors: ::std::vec::Vec<::std::string::String>,
    pub mode: ConnectorPolicyDenyBodyMode,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tags: ::std::option::Option<ConnectorPolicyTags>,
    pub tools: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
}
///`ConnectorPolicyDenyBodyMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorPolicyDenyBodyMode {
    #[serde(rename = "deny")]
    Deny,
}
impl ::std::fmt::Display for ConnectorPolicyDenyBodyMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Deny => f.write_str("deny"),
        }
    }
}
impl ::std::str::FromStr for ConnectorPolicyDenyBodyMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "deny" => Ok(Self::Deny),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicyDenyBodyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorPolicyDenyBodyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorPolicyEffectiveAllow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyEffectiveAllow {
    pub connectors: ::std::vec::Vec<::std::string::String>,
    pub issued_at_ms: i64,
    pub mode: ConnectorPolicyEffectiveAllowMode,
    pub revision: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tags: ::std::option::Option<ConnectorPolicyTags>,
    pub tools: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
    pub version: ConnectorPolicyEffectiveAllowVersion,
}
///`ConnectorPolicyEffectiveAllowMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorPolicyEffectiveAllowMode {
    #[serde(rename = "allow")]
    Allow,
}
impl ::std::fmt::Display for ConnectorPolicyEffectiveAllowMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Allow => f.write_str("allow"),
        }
    }
}
impl ::std::str::FromStr for ConnectorPolicyEffectiveAllowMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "allow" => Ok(Self::Allow),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicyEffectiveAllowMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorPolicyEffectiveAllowMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorPolicyEffectiveAllowVersion`
#[derive(::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ConnectorPolicyEffectiveAllowVersion(i64);
impl ::std::ops::Deref for ConnectorPolicyEffectiveAllowVersion {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveAllowVersion> for i64 {
    fn from(value: ConnectorPolicyEffectiveAllowVersion) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorPolicyEffectiveAllowVersion {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value
            .parse::<i64>()
            .map_err(|e| ::std::string::ToString::to_string(&e).into())
            .and_then(Self::try_from)
    }
}
impl ::std::convert::TryFrom<i64> for ConnectorPolicyEffectiveAllowVersion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: i64,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if ![1_i64].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorPolicyEffectiveAllowVersion {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<i64>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
    }
}
///`ConnectorPolicyEffectiveDeny`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyEffectiveDeny {
    pub disabled_connectors: ::std::vec::Vec<::std::string::String>,
    pub issued_at_ms: i64,
    pub mode: ConnectorPolicyEffectiveDenyMode,
    pub revision: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tags: ::std::option::Option<ConnectorPolicyTags>,
    pub tools: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
    pub version: ConnectorPolicyEffectiveDenyVersion,
}
///`ConnectorPolicyEffectiveDenyAll`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyEffectiveDenyAll {
    pub issued_at_ms: i64,
    pub mode: ConnectorPolicyEffectiveDenyAllMode,
    pub revision: ::std::string::String,
    pub version: ConnectorPolicyEffectiveDenyAllVersion,
}
///`ConnectorPolicyEffectiveDenyAllMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorPolicyEffectiveDenyAllMode {
    #[serde(rename = "deny-all")]
    DenyAll,
}
impl ::std::fmt::Display for ConnectorPolicyEffectiveDenyAllMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::DenyAll => f.write_str("deny-all"),
        }
    }
}
impl ::std::str::FromStr for ConnectorPolicyEffectiveDenyAllMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "deny-all" => Ok(Self::DenyAll),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicyEffectiveDenyAllMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorPolicyEffectiveDenyAllMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorPolicyEffectiveDenyAllVersion`
#[derive(::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ConnectorPolicyEffectiveDenyAllVersion(i64);
impl ::std::ops::Deref for ConnectorPolicyEffectiveDenyAllVersion {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveDenyAllVersion> for i64 {
    fn from(value: ConnectorPolicyEffectiveDenyAllVersion) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorPolicyEffectiveDenyAllVersion {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value
            .parse::<i64>()
            .map_err(|e| ::std::string::ToString::to_string(&e).into())
            .and_then(Self::try_from)
    }
}
impl ::std::convert::TryFrom<i64> for ConnectorPolicyEffectiveDenyAllVersion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: i64,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if ![1_i64].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorPolicyEffectiveDenyAllVersion {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<i64>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
    }
}
///`ConnectorPolicyEffectiveDenyMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorPolicyEffectiveDenyMode {
    #[serde(rename = "deny")]
    Deny,
}
impl ::std::fmt::Display for ConnectorPolicyEffectiveDenyMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Deny => f.write_str("deny"),
        }
    }
}
impl ::std::str::FromStr for ConnectorPolicyEffectiveDenyMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "deny" => Ok(Self::Deny),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicyEffectiveDenyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorPolicyEffectiveDenyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorPolicyEffectiveDenyVersion`
#[derive(::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ConnectorPolicyEffectiveDenyVersion(i64);
impl ::std::ops::Deref for ConnectorPolicyEffectiveDenyVersion {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveDenyVersion> for i64 {
    fn from(value: ConnectorPolicyEffectiveDenyVersion) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorPolicyEffectiveDenyVersion {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value
            .parse::<i64>()
            .map_err(|e| ::std::string::ToString::to_string(&e).into())
            .and_then(Self::try_from)
    }
}
impl ::std::convert::TryFrom<i64> for ConnectorPolicyEffectiveDenyVersion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: i64,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if ![1_i64].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorPolicyEffectiveDenyVersion {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<i64>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
    }
}
///`ConnectorPolicyEffectiveUnrestricted`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyEffectiveUnrestricted {
    pub issued_at_ms: i64,
    pub mode: ConnectorPolicyEffectiveUnrestrictedMode,
    pub revision: ::std::string::String,
    pub version: ConnectorPolicyEffectiveUnrestrictedVersion,
}
///`ConnectorPolicyEffectiveUnrestrictedMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorPolicyEffectiveUnrestrictedMode {
    #[serde(rename = "unrestricted")]
    Unrestricted,
}
impl ::std::fmt::Display for ConnectorPolicyEffectiveUnrestrictedMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unrestricted => f.write_str("unrestricted"),
        }
    }
}
impl ::std::str::FromStr for ConnectorPolicyEffectiveUnrestrictedMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "unrestricted" => Ok(Self::Unrestricted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicyEffectiveUnrestrictedMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorPolicyEffectiveUnrestrictedMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorPolicyEffectiveUnrestrictedVersion`
#[derive(::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ConnectorPolicyEffectiveUnrestrictedVersion(i64);
impl ::std::ops::Deref for ConnectorPolicyEffectiveUnrestrictedVersion {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveUnrestrictedVersion> for i64 {
    fn from(value: ConnectorPolicyEffectiveUnrestrictedVersion) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorPolicyEffectiveUnrestrictedVersion {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value
            .parse::<i64>()
            .map_err(|e| ::std::string::ToString::to_string(&e).into())
            .and_then(Self::try_from)
    }
}
impl ::std::convert::TryFrom<i64> for ConnectorPolicyEffectiveUnrestrictedVersion {
    type Error = self::error::ConversionError;
    fn try_from(
        value: i64,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if ![1_i64].contains(&value) {
            Err("invalid value".into())
        } else {
            Ok(Self(value))
        }
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorPolicyEffectiveUnrestrictedVersion {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        Self::try_from(<i64>::deserialize(deserializer)?)
            .map_err(|e| { <D::Error as ::serde::de::Error>::custom(e.to_string()) })
    }
}
///`ConnectorPolicyGetResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyGetResult {
    pub effective: ConnectorPolicyGetResultEffective,
    pub layers: ::std::vec::Vec<ConnectorPolicyLayer>,
}
///`ConnectorPolicyGetResultEffective`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConnectorPolicyGetResultEffective {
    Unrestricted(ConnectorPolicyEffectiveUnrestricted),
    DenyAll(ConnectorPolicyEffectiveDenyAll),
    Allow(ConnectorPolicyEffectiveAllow),
    Deny(ConnectorPolicyEffectiveDeny),
}
impl ::std::convert::From<ConnectorPolicyEffectiveUnrestricted>
for ConnectorPolicyGetResultEffective {
    fn from(value: ConnectorPolicyEffectiveUnrestricted) -> Self {
        Self::Unrestricted(value)
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveDenyAll>
for ConnectorPolicyGetResultEffective {
    fn from(value: ConnectorPolicyEffectiveDenyAll) -> Self {
        Self::DenyAll(value)
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveAllow>
for ConnectorPolicyGetResultEffective {
    fn from(value: ConnectorPolicyEffectiveAllow) -> Self {
        Self::Allow(value)
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveDeny>
for ConnectorPolicyGetResultEffective {
    fn from(value: ConnectorPolicyEffectiveDeny) -> Self {
        Self::Deny(value)
    }
}
///`ConnectorPolicyLayer`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyLayer {
    pub body: ConnectorPolicyLayerBody,
    pub kind: ConnectorPolicyLayerKind,
    pub revision: ::std::string::String,
}
///`ConnectorPolicyLayerBody`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConnectorPolicyLayerBody {
    UnrestrictedBody(ConnectorPolicyUnrestrictedBody),
    DenyAllBody(ConnectorPolicyDenyAllBody),
    AllowBody(ConnectorPolicyAllowBody),
    DenyBody(ConnectorPolicyDenyBody),
}
impl ::std::convert::From<ConnectorPolicyUnrestrictedBody> for ConnectorPolicyLayerBody {
    fn from(value: ConnectorPolicyUnrestrictedBody) -> Self {
        Self::UnrestrictedBody(value)
    }
}
impl ::std::convert::From<ConnectorPolicyDenyAllBody> for ConnectorPolicyLayerBody {
    fn from(value: ConnectorPolicyDenyAllBody) -> Self {
        Self::DenyAllBody(value)
    }
}
impl ::std::convert::From<ConnectorPolicyAllowBody> for ConnectorPolicyLayerBody {
    fn from(value: ConnectorPolicyAllowBody) -> Self {
        Self::AllowBody(value)
    }
}
impl ::std::convert::From<ConnectorPolicyDenyBody> for ConnectorPolicyLayerBody {
    fn from(value: ConnectorPolicyDenyBody) -> Self {
        Self::DenyBody(value)
    }
}
///`ConnectorPolicyLayerKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorPolicyLayerKind {
    #[serde(rename = "org")]
    Org,
    #[serde(rename = "role")]
    Role,
    #[serde(rename = "member")]
    Member,
}
impl ::std::fmt::Display for ConnectorPolicyLayerKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Org => f.write_str("org"),
            Self::Role => f.write_str("role"),
            Self::Member => f.write_str("member"),
        }
    }
}
impl ::std::str::FromStr for ConnectorPolicyLayerKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "org" => Ok(Self::Org),
            "role" => Ok(Self::Role),
            "member" => Ok(Self::Member),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicyLayerKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorPolicyLayerKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorPolicySetParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicySetParams {
    pub change: ConnectorPolicySetParamsChange,
    pub expected_revision: ConnectorPolicySetParamsExpectedRevision,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ConnectorPolicySetParamsChange`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConnectorPolicySetParamsChange {
    ToolsChange(ToolsChange),
    ConnectorChange(ConnectorChange),
}
impl ::std::convert::From<ToolsChange> for ConnectorPolicySetParamsChange {
    fn from(value: ToolsChange) -> Self {
        Self::ToolsChange(value)
    }
}
impl ::std::convert::From<ConnectorChange> for ConnectorPolicySetParamsChange {
    fn from(value: ConnectorChange) -> Self {
        Self::ConnectorChange(value)
    }
}
///`ConnectorPolicySetParamsExpectedRevision`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ConnectorPolicySetParamsExpectedRevision(::std::string::String);
impl ::std::ops::Deref for ConnectorPolicySetParamsExpectedRevision {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ConnectorPolicySetParamsExpectedRevision>
for ::std::string::String {
    fn from(value: ConnectorPolicySetParamsExpectedRevision) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorPolicySetParamsExpectedRevision {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicySetParamsExpectedRevision {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(||
        { ::regress::Regex::with_flags("^[0-7][0-9A-HJKMNP-TV-Z]{25}$", "u").unwrap() });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[0-7][0-9A-HJKMNP-TV-Z]{25}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorPolicySetParamsExpectedRevision {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorPolicySetParamsExpectedRevision {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ConnectorPolicySetResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicySetResult {
    pub effective: ConnectorPolicySetResultEffective,
    pub revision: ::std::string::String,
}
///`ConnectorPolicySetResultEffective`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConnectorPolicySetResultEffective {
    Unrestricted(ConnectorPolicyEffectiveUnrestricted),
    DenyAll(ConnectorPolicyEffectiveDenyAll),
    Allow(ConnectorPolicyEffectiveAllow),
    Deny(ConnectorPolicyEffectiveDeny),
}
impl ::std::convert::From<ConnectorPolicyEffectiveUnrestricted>
for ConnectorPolicySetResultEffective {
    fn from(value: ConnectorPolicyEffectiveUnrestricted) -> Self {
        Self::Unrestricted(value)
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveDenyAll>
for ConnectorPolicySetResultEffective {
    fn from(value: ConnectorPolicyEffectiveDenyAll) -> Self {
        Self::DenyAll(value)
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveAllow>
for ConnectorPolicySetResultEffective {
    fn from(value: ConnectorPolicyEffectiveAllow) -> Self {
        Self::Allow(value)
    }
}
impl ::std::convert::From<ConnectorPolicyEffectiveDeny>
for ConnectorPolicySetResultEffective {
    fn from(value: ConnectorPolicyEffectiveDeny) -> Self {
        Self::Deny(value)
    }
}
///`ConnectorPolicyTags`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ConnectorPolicyTags {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub disable: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enable: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`ConnectorPolicyUnrestrictedBody`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorPolicyUnrestrictedBody {
    pub mode: ConnectorPolicyUnrestrictedBodyMode,
}
///`ConnectorPolicyUnrestrictedBodyMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorPolicyUnrestrictedBodyMode {
    #[serde(rename = "unrestricted")]
    Unrestricted,
}
impl ::std::fmt::Display for ConnectorPolicyUnrestrictedBodyMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Unrestricted => f.write_str("unrestricted"),
        }
    }
}
impl ::std::str::FromStr for ConnectorPolicyUnrestrictedBodyMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "unrestricted" => Ok(Self::Unrestricted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorPolicyUnrestrictedBodyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorPolicyUnrestrictedBodyMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorRow {
    pub connected: bool,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub connection_status: ::std::option::Option<ConnectorRowConnectionStatus>,
    pub connector: ::std::string::String,
    pub enabled: bool,
    pub gateway_disabled_tools: ::std::vec::Vec<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub status_reason: ::std::option::Option<::std::string::String>,
}
///`ConnectorRowConnectionStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorRowConnectionStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "revoked")]
    Revoked,
    #[serde(rename = "inactive")]
    Inactive,
}
impl ::std::fmt::Display for ConnectorRowConnectionStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pending => f.write_str("pending"),
            Self::Active => f.write_str("active"),
            Self::Failed => f.write_str("failed"),
            Self::Expired => f.write_str("expired"),
            Self::Revoked => f.write_str("revoked"),
            Self::Inactive => f.write_str("inactive"),
        }
    }
}
impl ::std::str::FromStr for ConnectorRowConnectionStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pending" => Ok(Self::Pending),
            "active" => Ok(Self::Active),
            "failed" => Ok(Self::Failed),
            "expired" => Ok(Self::Expired),
            "revoked" => Ok(Self::Revoked),
            "inactive" => Ok(Self::Inactive),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorRowConnectionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorRowConnectionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorToolFacet`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorToolFacet {
    #[serde(rename = "read")]
    Read,
    #[serde(rename = "write")]
    Write,
    #[serde(rename = "destructive")]
    Destructive,
    #[serde(rename = "unclassified")]
    Unclassified,
}
impl ::std::fmt::Display for ConnectorToolFacet {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Read => f.write_str("read"),
            Self::Write => f.write_str("write"),
            Self::Destructive => f.write_str("destructive"),
            Self::Unclassified => f.write_str("unclassified"),
        }
    }
}
impl ::std::str::FromStr for ConnectorToolFacet {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "read" => Ok(Self::Read),
            "write" => Ok(Self::Write),
            "destructive" => Ok(Self::Destructive),
            "unclassified" => Ok(Self::Unclassified),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorToolFacet {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorToolFacet {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorToolRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorToolRow {
    pub categories: ::std::vec::Vec<::std::string::String>,
    pub deprecated: bool,
    pub description: ::std::string::String,
    pub facet: ConnectorToolFacet,
    pub hints: ::std::vec::Vec<::std::string::String>,
    pub name: ::std::string::String,
    pub no_auth: bool,
    pub slug: ::std::string::String,
}
///`ConnectorToolsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorToolsParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub refresh: bool,
    pub slug: ::std::string::String,
}
///`ConnectorToolsResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorToolsResult {
    pub connector: ::std::string::String,
    pub etag: ::std::string::String,
    pub fetched_at: f64,
    pub source: ConnectorToolsSource,
    pub stale: bool,
    pub toolkit_version: ::std::string::String,
    pub tools: ::std::vec::Vec<ConnectorToolRow>,
}
///`ConnectorToolsSource`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorToolsSource {
    #[serde(rename = "cache")]
    Cache,
    #[serde(rename = "network")]
    Network,
    #[serde(rename = "revalidated")]
    Revalidated,
}
impl ::std::fmt::Display for ConnectorToolsSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Cache => f.write_str("cache"),
            Self::Network => f.write_str("network"),
            Self::Revalidated => f.write_str("revalidated"),
        }
    }
}
impl ::std::str::FromStr for ConnectorToolsSource {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "cache" => Ok(Self::Cache),
            "network" => Ok(Self::Network),
            "revalidated" => Ok(Self::Revalidated),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorToolsSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorToolsSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorsCatalogResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorsCatalogResult {
    pub connectors: ::std::vec::Vec<ConnectorCatalogRow>,
}
///`ConnectorsConnectParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorsConnectParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub alias: ::std::option::Option<ConnectorsConnectParamsAlias>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub connection_id: ::std::option::Option<ConnectorsConnectParamsConnectionId>,
    pub connectors: ::std::vec::Vec<ConnectorsConnectParamsConnectorsItem>,
    pub owner: ConnectorsConnectParamsOwner,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub reconnect: bool,
}
///`ConnectorsConnectParamsAlias`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ConnectorsConnectParamsAlias(::std::string::String);
impl ::std::ops::Deref for ConnectorsConnectParamsAlias {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ConnectorsConnectParamsAlias> for ::std::string::String {
    fn from(value: ConnectorsConnectParamsAlias) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorsConnectParamsAlias {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorsConnectParamsAlias {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(||
        { ::regress::Regex::with_flags("^[a-z0-9][a-z0-9-]{0,31}$", "u").unwrap() });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[a-z0-9][a-z0-9-]{0,31}$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorsConnectParamsAlias {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorsConnectParamsAlias {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ConnectorsConnectParamsConnectionId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ConnectorsConnectParamsConnectionId(::std::string::String);
impl ::std::ops::Deref for ConnectorsConnectParamsConnectionId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ConnectorsConnectParamsConnectionId>
for ::std::string::String {
    fn from(value: ConnectorsConnectParamsConnectionId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorsConnectParamsConnectionId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorsConnectParamsConnectionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorsConnectParamsConnectionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorsConnectParamsConnectionId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ConnectorsConnectParamsConnectorsItem`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct ConnectorsConnectParamsConnectorsItem(::std::string::String);
impl ::std::ops::Deref for ConnectorsConnectParamsConnectorsItem {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ConnectorsConnectParamsConnectorsItem>
for ::std::string::String {
    fn from(value: ConnectorsConnectParamsConnectorsItem) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for ConnectorsConnectParamsConnectorsItem {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorsConnectParamsConnectorsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        static PATTERN: ::std::sync::LazyLock<::regress::Regex> = ::std::sync::LazyLock::new(||
        { ::regress::Regex::with_flags("^[a-z0-9][a-z0-9_-]*$", "u").unwrap() });
        if PATTERN.find(value).is_none() {
            return Err("doesn't match pattern \"^[a-z0-9][a-z0-9_-]*$\"".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ConnectorsConnectParamsConnectorsItem {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for ConnectorsConnectParamsConnectorsItem {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`ConnectorsConnectParamsOwner`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConnectorsConnectParamsOwner {
    SessionOwner(SessionOwner),
    AccountOwner(AccountOwner),
}
impl ::std::convert::From<SessionOwner> for ConnectorsConnectParamsOwner {
    fn from(value: SessionOwner) -> Self {
        Self::SessionOwner(value)
    }
}
impl ::std::convert::From<AccountOwner> for ConnectorsConnectParamsOwner {
    fn from(value: AccountOwner) -> Self {
        Self::AccountOwner(value)
    }
}
///``methods_connectors._reissue`` / ``managed._off_desktop_result``: the operation the connect opened; ``status``/``note`` ride along from the tool result.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorsConnectResult {
    pub deadline_at: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub note: ::std::option::Option<::std::string::String>,
    pub op_id: ::std::string::String,
    pub seq: i64,
    pub settled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub settled_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub settled_by: ::std::option::Option<ConnectionSettleReason>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<ConnectorsConnectResultStatus>,
    pub targets: ::std::vec::Vec<ConnectionOperationTarget>,
}
///`ConnectorsConnectResultStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ConnectorsConnectResultStatus {
    #[serde(rename = "initiated")]
    Initiated,
    #[serde(rename = "settled")]
    Settled,
}
impl ::std::fmt::Display for ConnectorsConnectResultStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Initiated => f.write_str("initiated"),
            Self::Settled => f.write_str("settled"),
        }
    }
}
impl ::std::str::FromStr for ConnectorsConnectResultStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "initiated" => Ok(Self::Initiated),
            "settled" => Ok(Self::Settled),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ConnectorsConnectResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ConnectorsConnectResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ConnectorsListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorsListParams {
    pub owner: ConnectorsListParamsOwner,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ConnectorsListParamsOwner`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ConnectorsListParamsOwner {
    SessionOwner(SessionOwner),
    AccountOwner(AccountOwner),
}
impl ::std::convert::From<SessionOwner> for ConnectorsListParamsOwner {
    fn from(value: SessionOwner) -> Self {
        Self::SessionOwner(value)
    }
}
impl ::std::convert::From<AccountOwner> for ConnectorsListParamsOwner {
    fn from(value: AccountOwner) -> Self {
        Self::AccountOwner(value)
    }
}
///`ConnectorsListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ConnectorsListResult {
    pub available: bool,
    pub connectors: ::std::vec::Vec<ConnectorRow>,
}
///`ContextCategory`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ContextCategory {
    pub color: ::std::string::String,
    pub id: ::std::string::String,
    pub label: ::std::string::String,
    pub tokens: i64,
}
///One row of ``agent.context_file_sources.list_context_file_sources``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ContextFileSource {
    pub chars: i64,
    pub est_tokens: i64,
    pub label: ::std::string::String,
    pub loaded: bool,
    pub path: ::std::string::String,
    pub status: ::std::string::String,
}
///`CorrectionStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CorrectionStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "redirected")]
    Redirected,
    #[serde(rename = "rejected")]
    Rejected,
}
impl ::std::fmt::Display for CorrectionStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Redirected => f.write_str("redirected"),
            Self::Rejected => f.write_str("rejected"),
        }
    }
}
impl ::std::str::FromStr for CorrectionStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "redirected" => Ok(Self::Redirected),
            "rejected" => Ok(Self::Rejected),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CorrectionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CorrectionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CronAction`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum CronAction {
    #[serde(rename = "list")]
    List,
    #[serde(rename = "add")]
    Add,
    #[serde(rename = "remove")]
    Remove,
    #[serde(rename = "pause")]
    Pause,
    #[serde(rename = "resume")]
    Resume,
}
impl ::std::fmt::Display for CronAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::List => f.write_str("list"),
            Self::Add => f.write_str("add"),
            Self::Remove => f.write_str("remove"),
            Self::Pause => f.write_str("pause"),
            Self::Resume => f.write_str("resume"),
        }
    }
}
impl ::std::str::FromStr for CronAction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "list" => Ok(Self::List),
            "add" => Ok(Self::Add),
            "remove" => Ok(Self::Remove),
            "pause" => Ok(Self::Pause),
            "resume" => Ok(Self::Resume),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for CronAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for CronAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`CronAdmissionParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CronAdmissionParams {
    pub admission_id: ::std::string::String,
    pub session_id: ::std::string::String,
}
///`CronCancelResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CronCancelResult {
    pub ok: bool,
}
///``cron/job_args.py::_format_job``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CronJobRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub attach_to_session: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub base_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_from: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub continuity: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub deliver: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::default_bool::<true>")]
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled_toolsets: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    pub job_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_delivery_error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_delivery_unverified: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_fire_error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_run_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub monitor_script: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::cron_job_row_monitor_state")]
    pub monitor_state: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub monitor_url: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub next_run_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_agent: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub paused_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub paused_reason: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub prompt_preview: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning_effort: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::cron_job_row_repeat")]
    pub repeat: CronJobRowRepeat,
    #[serde(default = "defaults::cron_job_row_schedule")]
    pub schedule: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub script: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skill: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub skills: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub workdir: ::std::option::Option<::std::string::String>,
}
///`CronJobRowRepeat`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum CronJobRowRepeat {
    Integer(i64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for CronJobRowRepeat {
    fn default() -> Self {
        CronJobRowRepeat::Null
    }
}
impl ::std::convert::From<i64> for CronJobRowRepeat {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///`CronManageParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CronManageParams {
    #[serde(default = "defaults::cron_manage_params_action")]
    pub action: CronAction,
    #[serde(default = "defaults::cron_manage_params_continuity")]
    pub continuity: CronManageParamsContinuity,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub deliver: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::cron_manage_params_include_disabled")]
    pub include_disabled: CronManageParamsIncludeDisabled,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::cron_manage_params_repeat")]
    pub repeat: CronManageParamsRepeat,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub schedule: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for CronManageParams {
    fn default() -> Self {
        Self {
            action: defaults::cron_manage_params_action(),
            continuity: defaults::cron_manage_params_continuity(),
            deliver: Default::default(),
            include_disabled: defaults::cron_manage_params_include_disabled(),
            name: Default::default(),
            profile: Default::default(),
            prompt: Default::default(),
            repeat: defaults::cron_manage_params_repeat(),
            schedule: Default::default(),
        }
    }
}
///`CronManageParamsContinuity`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum CronManageParamsContinuity {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for CronManageParamsContinuity {
    fn default() -> Self {
        CronManageParamsContinuity::Null
    }
}
impl ::std::convert::From<bool> for CronManageParamsContinuity {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`CronManageParamsIncludeDisabled`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum CronManageParamsIncludeDisabled {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for CronManageParamsIncludeDisabled {
    fn default() -> Self {
        CronManageParamsIncludeDisabled::Null
    }
}
impl ::std::convert::From<bool> for CronManageParamsIncludeDisabled {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`CronManageParamsRepeat`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum CronManageParamsRepeat {
    Integer(i64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for CronManageParamsRepeat {
    fn default() -> Self {
        CronManageParamsRepeat::Null
    }
}
impl ::std::convert::From<i64> for CronManageParamsRepeat {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
/**Pass-through of ``tools/cronjob_tools.py::cronjob`` JSON: ``list`` → ``jobs``/``count``
(+ ``scoped`` when profile-scoped); ``add`` → the created job's summary + ``job``; ``remove`` →
``removed_job``; ``pause``/``resume`` → ``job``. A tool-level failure lands in ``error``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CronManageResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub deliver: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub gateway_running: ::std::option::Option<bool>,
    #[serde(default = "defaults::cron_manage_result_guidance")]
    pub guidance: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub job: ::std::option::Option<CronJobRow>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub job_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub jobs: ::std::option::Option<::std::vec::Vec<CronJobRow>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub next_run_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub removed_job: ::std::option::Option<CronRemovedJob>,
    #[serde(default = "defaults::cron_manage_result_repeat")]
    pub repeat: CronManageResultRepeat,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub schedule: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scoped: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skill: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skills: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub success: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub warning: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for CronManageResult {
    fn default() -> Self {
        Self {
            count: Default::default(),
            deliver: Default::default(),
            error: Default::default(),
            gateway_running: Default::default(),
            guidance: defaults::cron_manage_result_guidance(),
            job: Default::default(),
            job_id: Default::default(),
            jobs: Default::default(),
            message: Default::default(),
            name: Default::default(),
            next_run_at: Default::default(),
            removed_job: Default::default(),
            repeat: defaults::cron_manage_result_repeat(),
            schedule: Default::default(),
            scoped: Default::default(),
            skill: Default::default(),
            skills: Default::default(),
            success: Default::default(),
            warning: Default::default(),
        }
    }
}
///`CronManageResultRepeat`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum CronManageResultRepeat {
    Integer(i64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for CronManageResultRepeat {
    fn default() -> Self {
        CronManageResultRepeat::Null
    }
}
impl ::std::convert::From<i64> for CronManageResultRepeat {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///`CronRemovedJob`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CronRemovedJob {
    pub id: ::std::string::String,
    #[serde(default)]
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub schedule: ::std::option::Option<::std::string::String>,
}
///`CronRunParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CronRunParams {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub extra_prompt: ::std::option::Option<::std::string::String>,
    pub job_id: ::std::string::String,
    pub request_id: ::std::string::String,
}
/**``result`` is the ``run_job`` tuple once terminal; ``recover`` adds the frozen ``job`` and
answers ``status='missing'`` for a firing that was never admitted.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CronStatusResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub job: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub job_flags: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub result: ::std::option::Option<::std::vec::Vec<::serde_json::Value>>,
    pub status: ::std::string::String,
}
///`CronSubmitResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CronSubmitResult {
    pub admission_id: ::std::string::String,
    pub session_id: ::std::string::String,
}
///`CurrentSubscription`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CurrentSubscription {
    pub cancel_at_period_end: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cancellation_effective_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cancellation_effective_display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credits_remaining: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cycle_ends_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub monthly_credits: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_downgrade_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_downgrade_display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_downgrade_tier_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tier_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tier_name: ::std::option::Option<::std::string::String>,
}
///`DelegationPauseParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DelegationPauseParams {
    #[serde(default = "defaults::default_bool::<true>")]
    pub paused: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for DelegationPauseParams {
    fn default() -> Self {
        Self {
            paused: defaults::default_bool::<true>(),
            profile: Default::default(),
        }
    }
}
///`DelegationPauseResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DelegationPauseResult {
    pub paused: bool,
}
///`DelegationStatusResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DelegationStatusResult {
    pub active: ::std::vec::Vec<ActiveSubagent>,
    pub max_concurrent_children: i64,
    pub max_spawn_depth: i64,
    pub paused: bool,
}
///`DiagnosticsShareNousParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct DiagnosticsShareNousParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_context: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub extra_files: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub log_lines: ::std::option::Option<i64>,
}
///Structured envelope: ``ok=False`` + ``error`` renders inline instead of failing the RPC.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DiagnosticsShareNousResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub expires_at: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub upload_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub view_url: ::std::option::Option<::std::string::String>,
}
///``methods_projects._discover_repos_payload`` row: a git root with session totals.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DiscoveredRepo {
    #[serde(default)]
    pub label: ::std::string::String,
    #[serde(default)]
    pub last_active: f64,
    pub root: ::std::string::String,
    #[serde(default)]
    pub sessions: i64,
}
///``apps/shared/src/slash.ts::parseCommandDispatch`` branches on this.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum DispatchType {
    #[serde(rename = "exec")]
    Exec,
    #[serde(rename = "alias")]
    Alias,
    #[serde(rename = "plugin")]
    Plugin,
    #[serde(rename = "send")]
    Send,
    #[serde(rename = "skill")]
    Skill,
    #[serde(rename = "prefill")]
    Prefill,
}
impl ::std::fmt::Display for DispatchType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Exec => f.write_str("exec"),
            Self::Alias => f.write_str("alias"),
            Self::Plugin => f.write_str("plugin"),
            Self::Send => f.write_str("send"),
            Self::Skill => f.write_str("skill"),
            Self::Prefill => f.write_str("prefill"),
        }
    }
}
impl ::std::str::FromStr for DispatchType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "exec" => Ok(Self::Exec),
            "alias" => Ok(Self::Alias),
            "plugin" => Ok(Self::Plugin),
            "send" => Ok(Self::Send),
            "skill" => Ok(Self::Skill),
            "prefill" => Ok(Self::Prefill),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for DispatchType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for DispatchType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///A persisted Docker sandbox kept on the previous default image; the user decides the switch.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayImageSwitch {
    pub containers: i64,
    pub current_image: ::std::string::String,
    pub target_image: ::std::string::String,
}
///`DisplayInstallDonePayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayInstallDonePayload {
    pub code: i64,
    pub profile_key: ::std::string::String,
    pub status: DisplayStatus,
}
///`DisplayInstallLogPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayInstallLogPayload {
    pub line: ::std::string::String,
    pub profile_key: ::std::string::String,
}
///`DisplayInstallResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayInstallResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<::std::string::String>,
    pub profile_key: ::std::string::String,
    pub started: bool,
}
///`DisplayInstallSudoParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayInstallSudoParams {
    pub profile_key: ::std::string::String,
    pub session_id: ::std::string::String,
}
/**``tools/bot_desktop/lease.py::Lease`` as clients may see it: the holder's viewer id is a
capability and never leaves the gateway; ``viewer_hash`` lets the holder recognise itself.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayLease {
    pub epoch: i64,
    pub holder: LeaseHolder,
    #[serde(default)]
    pub reason: ::std::string::String,
    pub since: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub viewer_hash: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::display_lease_viewer_id")]
    pub viewer_id: (),
}
///`DisplayLeaseAcquireParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayLeaseAcquireParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    pub viewer_id: ::std::string::String,
}
///`DisplayLeasePayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayLeasePayload {
    pub lease: DisplayLease,
    pub profile_key: ::std::string::String,
}
///`DisplayLeaseReleaseParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct DisplayLeaseReleaseParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub force: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub viewer_id: ::std::option::Option<::std::string::String>,
}
///`DisplayLeaseResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayLeaseResult {
    pub lease: DisplayLease,
}
///`DisplayObserveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct DisplayObserveParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub viewer_id: ::std::option::Option<::std::string::String>,
}
///`DisplayObserveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayObserveResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub blocker: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub browser: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    pub geometry: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_switch: ::std::option::Option<DisplayImageSwitch>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub install_command: ::std::option::Option<::std::string::String>,
    pub installed: bool,
    pub lease: DisplayLease,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_available_mb: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_limit_mb: ::std::option::Option<i64>,
    pub missing: ::std::vec::Vec<::std::string::String>,
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    #[serde(default = "defaults::display_observe_result_placement")]
    pub placement: ::std::string::String,
    pub profile: ::std::string::String,
    pub profile_key: ::std::string::String,
    pub running: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub socket: ::std::option::Option<::std::string::String>,
    pub supported: bool,
    pub ticket: ::std::string::String,
    pub viewer_id: ::std::string::String,
}
///``tools/bot_desktop/runtime.py::DesktopStatus`` plus the lease and the profile it speaks for.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayStatus {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub blocker: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub browser: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    pub geometry: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_switch: ::std::option::Option<DisplayImageSwitch>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub install_command: ::std::option::Option<::std::string::String>,
    pub installed: bool,
    pub lease: DisplayLease,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_available_mb: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_limit_mb: ::std::option::Option<i64>,
    pub missing: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    #[serde(default = "defaults::display_status_placement")]
    pub placement: ::std::string::String,
    pub profile: ::std::string::String,
    pub profile_key: ::std::string::String,
    pub running: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub socket: ::std::option::Option<::std::string::String>,
    pub supported: bool,
}
///`DisplayStatusPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayStatusPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub blocker: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub browser: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    pub geometry: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_switch: ::std::option::Option<DisplayImageSwitch>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub install_command: ::std::option::Option<::std::string::String>,
    pub installed: bool,
    pub lease: DisplayLease,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_available_mb: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_limit_mb: ::std::option::Option<i64>,
    pub missing: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    #[serde(default = "defaults::display_status_payload_placement")]
    pub placement: ::std::string::String,
    pub profile: ::std::string::String,
    pub profile_key: ::std::string::String,
    pub running: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub socket: ::std::option::Option<::std::string::String>,
    pub supported: bool,
}
///`DisplayStopParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct DisplayStopParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub force: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`DisplayStopResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplayStopResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub blocker: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub browser: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    pub geometry: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_switch: ::std::option::Option<DisplayImageSwitch>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub install_command: ::std::option::Option<::std::string::String>,
    pub installed: bool,
    pub lease: DisplayLease,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_available_mb: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_limit_mb: ::std::option::Option<i64>,
    pub missing: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    #[serde(default = "defaults::display_stop_result_placement")]
    pub placement: ::std::string::String,
    pub profile: ::std::string::String,
    pub profile_key: ::std::string::String,
    pub running: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub socket: ::std::option::Option<::std::string::String>,
    pub stopped: bool,
    pub supported: bool,
}
///`DisplaySwitchSandboxImageParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplaySwitchSandboxImageParams {
    #[serde(default = "defaults::default_bool::<true>")]
    pub approve: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for DisplaySwitchSandboxImageParams {
    fn default() -> Self {
        Self {
            approve: defaults::default_bool::<true>(),
            profile: Default::default(),
        }
    }
}
///`DisplaySwitchSandboxImageResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct DisplaySwitchSandboxImageResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub blocker: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub browser: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    pub docker_image: ::std::string::String,
    pub geometry: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_switch: ::std::option::Option<DisplayImageSwitch>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub install_command: ::std::option::Option<::std::string::String>,
    pub installed: bool,
    pub lease: DisplayLease,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_available_mb: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub memory_limit_mb: ::std::option::Option<i64>,
    pub missing: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    #[serde(default = "defaults::display_switch_sandbox_image_result_placement")]
    pub placement: ::std::string::String,
    pub profile: ::std::string::String,
    pub profile_key: ::std::string::String,
    pub running: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub socket: ::std::option::Option<::std::string::String>,
    pub supported: bool,
}
/**``data_url`` is null while the screen is stopped or while a human holds the lease
(``suppressed``): the frame may show what they are typing.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct DisplayThumbnailResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub data_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub suppressed: ::std::option::Option<::std::string::String>,
}
///`EmptyRequestParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct EmptyRequestParams {
    pub session_id: ::std::string::String,
}
///`EmptyResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct EmptyResult(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for EmptyResult {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<EmptyResult>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: EmptyResult) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for EmptyResult {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///Every ``_emit("error", …)`` site sets exactly ``message``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ErrorPayload {
    pub message: ::std::string::String,
}
/**``agent/error_surface.py::_surface`` — advisory {layer, code, retryable} (+ identity, + auth hint,
+ ``resets_at`` epoch seconds when the provider named when its limit lifts, + ``usage_limit`` on a
usage-window plan's limit).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ErrorSurface {
    pub code: ::std::string::String,
    pub layer: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resets_at: ::std::option::Option<f64>,
    pub retryable: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage_limit: ::std::option::Option<UsageLimit>,
}
///``async_delegation.failed_delegations_for_session`` row: one failed task of an async delegation.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FailedDelegation {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub completed_at: ::std::option::Option<f64>,
    pub delegation_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dispatched_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub goal: ::std::string::String,
    pub status: ::std::string::String,
    #[serde(default)]
    pub task_index: i64,
}
/**``path`` when the file is gateway-visible, else ``data_url`` carries the bytes; ``name`` labels
an uploaded file.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FileAttachParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub data_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub staged_upload: ::std::option::Option<StagedFileUpload>,
}
///`FileAttachResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FileAttachResult {
    pub attached: bool,
    pub name: ::std::string::String,
    pub path: ::std::string::String,
    pub ref_path: ::std::string::String,
    pub ref_text: ::std::string::String,
    pub uploaded: bool,
}
/**``hermes_cli/foreign_sessions_browser.py::list_foreign_sessions`` — ``id`` is an opaque
handle, never a path.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ForeignSessionRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub excerpt: ::std::string::String,
    pub id: ::std::string::String,
    pub label: ::std::string::String,
    pub mtime: f64,
    pub source: ForeignSource,
    #[serde(default)]
    pub title: ::std::string::String,
    #[serde(default)]
    pub turn_count: i64,
}
///`ForeignSource`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ForeignSource {
    #[serde(rename = "claude")]
    Claude,
    #[serde(rename = "codex")]
    Codex,
}
impl ::std::fmt::Display for ForeignSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Claude => f.write_str("claude"),
            Self::Codex => f.write_str("codex"),
        }
    }
}
impl ::std::str::FromStr for ForeignSource {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "claude" => Ok(Self::Claude),
            "codex" => Ok(Self::Codex),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ForeignSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ForeignSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ForeignTurn`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ForeignTurn {
    pub content: ::std::string::String,
    pub role: ::std::string::String,
}
///`FreeTierAckNoticeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FreeTierAckNoticeResult {
    pub acked: bool,
}
/**``hermes_cli/anon_challenge.py::BrowserChallenge.as_payload``: the ``free_tier.challenge``
event, and ``free_tier.status``'s ``challenge`` field for a client that connected after it.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FreeTierChallengePayload {
    #[serde(default)]
    pub attempt: i64,
    pub expires_in: i64,
    pub message: ::std::string::String,
    pub required: bool,
    #[serde(rename = "type")]
    pub type_: FreeTierChallengePayloadType,
    pub url: ::std::string::String,
}
///`FreeTierChallengePayloadType`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum FreeTierChallengePayloadType {
    #[serde(rename = "browser")]
    Browser,
}
impl ::std::fmt::Display for FreeTierChallengePayloadType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Browser => f.write_str("browser"),
        }
    }
}
impl ::std::str::FromStr for FreeTierChallengePayloadType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "browser" => Ok(Self::Browser),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for FreeTierChallengePayloadType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FreeTierChallengePayloadType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`FreeTierChallengeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FreeTierChallengeResult {
    pub accepted: bool,
}
///`FreeTierChallengeResultParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FreeTierChallengeResultParams {
    #[serde(default)]
    pub attempt: i64,
    pub outcome: FreeTierChallengeResultParamsOutcome,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub url: ::std::string::String,
}
///`FreeTierChallengeResultParamsOutcome`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum FreeTierChallengeResultParamsOutcome {
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "closed")]
    Closed,
    #[serde(rename = "timeout")]
    Timeout,
    #[serde(rename = "refused")]
    Refused,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "unsupported")]
    Unsupported,
}
impl ::std::fmt::Display for FreeTierChallengeResultParamsOutcome {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Done => f.write_str("done"),
            Self::Failed => f.write_str("failed"),
            Self::Closed => f.write_str("closed"),
            Self::Timeout => f.write_str("timeout"),
            Self::Refused => f.write_str("refused"),
            Self::Error => f.write_str("error"),
            Self::Unsupported => f.write_str("unsupported"),
        }
    }
}
impl ::std::str::FromStr for FreeTierChallengeResultParamsOutcome {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "done" => Ok(Self::Done),
            "failed" => Ok(Self::Failed),
            "closed" => Ok(Self::Closed),
            "timeout" => Ok(Self::Timeout),
            "refused" => Ok(Self::Refused),
            "error" => Ok(Self::Error),
            "unsupported" => Ok(Self::Unsupported),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for FreeTierChallengeResultParamsOutcome {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for FreeTierChallengeResultParamsOutcome {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`FreeTierClaimNudgeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FreeTierClaimNudgeParams {
    #[serde(default = "defaults::free_tier_claim_nudge_params_kind")]
    pub kind: FreeTierClaimNudgeParamsKind,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for FreeTierClaimNudgeParams {
    fn default() -> Self {
        Self {
            kind: defaults::free_tier_claim_nudge_params_kind(),
            profile: Default::default(),
        }
    }
}
///`FreeTierClaimNudgeParamsKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum FreeTierClaimNudgeParamsKind {
    #[serde(rename = "trial")]
    Trial,
    #[serde(rename = "connector")]
    Connector,
}
impl ::std::fmt::Display for FreeTierClaimNudgeParamsKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Trial => f.write_str("trial"),
            Self::Connector => f.write_str("connector"),
        }
    }
}
impl ::std::str::FromStr for FreeTierClaimNudgeParamsKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "trial" => Ok(Self::Trial),
            "connector" => Ok(Self::Connector),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for FreeTierClaimNudgeParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for FreeTierClaimNudgeParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for FreeTierClaimNudgeParamsKind {
    fn default() -> Self {
        FreeTierClaimNudgeParamsKind::Trial
    }
}
///`FreeTierClaimNudgeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FreeTierClaimNudgeResult {
    pub claimed: bool,
}
///`FreeTierProvisionResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FreeTierProvisionResult {
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_code: ::std::option::Option<::std::string::String>,
    pub has_guest: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub retry_after: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub retryable: ::std::option::Option<bool>,
}
/**``available`` = an identity exists AND the tier is on; whether inference runs on it is
``setup.runtime_check.free_tier_route``'s question.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct FreeTierStatusResult {
    pub available: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub challenge: ::std::option::Option<FreeTierChallengePayload>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub connector_nudge_due_in: ::std::option::Option<i64>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_code: ::std::option::Option<::std::string::String>,
    pub has_guest: bool,
    pub label: ::std::string::String,
    pub model: ::std::string::String,
    pub notice_pending: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nudge_due_in: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub retry_after: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub retryable: ::std::option::Option<bool>,
}
///`GatewayCapabilitiesResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GatewayCapabilitiesResult {
    pub per_session_exclusive_submit: bool,
}
///``tui_gateway/entry.py`` (stdio) / ``tui_gateway/ws.py`` (WebSocket) first frame.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GatewayReadyPayload {
    pub change_events: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub heartbeat: ::std::option::Option<bool>,
    pub replay_epoch: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_authority: ::std::option::Option<bool>,
    pub skin: SkinPayload,
}
///``hermes_cli/goals.py::GoalContract.to_dict``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct GoalContractSnapshot {
    #[serde(default)]
    pub boundaries: ::std::string::String,
    #[serde(default)]
    pub constraints: ::std::string::String,
    #[serde(default)]
    pub outcome: ::std::string::String,
    #[serde(default)]
    pub stop_when: ::std::string::String,
    #[serde(default)]
    pub verification: ::std::string::String,
}
///`GoalGateSnapshot`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GoalGateSnapshot {
    pub attempts: i64,
    pub command: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_exit_code: ::std::option::Option<i64>,
    pub max_retries: i64,
    pub timeout_seconds: i64,
}
///``methods_session_control.py::_safe_goal_snapshot`` — the frontend-safe GoalState subset.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GoalSnapshot {
    pub contract: GoalContractSnapshot,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<f64>,
    pub gates: ::std::vec::Vec<GoalGateSnapshot>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_verdict: ::std::option::Option<::std::string::String>,
    pub max_turns: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub paused_reason: ::std::option::Option<::std::string::String>,
    pub status: ::std::string::String,
    pub subgoals: ::std::vec::Vec<::std::string::String>,
    pub title: ::std::string::String,
    pub turns_used: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub updated_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub wait_barrier: ::std::option::Option<GoalSnapshotWaitBarrier>,
}
///`GoalSnapshotWaitBarrier`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum GoalSnapshotWaitBarrier {
    Until(WaitBarrierUntil),
    Target(WaitBarrierTarget),
}
impl ::std::convert::From<WaitBarrierUntil> for GoalSnapshotWaitBarrier {
    fn from(value: WaitBarrierUntil) -> Self {
        Self::Until(value)
    }
}
impl ::std::convert::From<WaitBarrierTarget> for GoalSnapshotWaitBarrier {
    fn from(value: WaitBarrierTarget) -> Self {
        Self::Target(value)
    }
}
///`GroupsApproveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsApproveParams {
    pub choice: ApprovalChoice,
    pub execution_generation: i64,
    pub member_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub request_id: ::std::string::String,
    pub room_id: ::std::string::String,
    pub task_id: ::std::string::String,
}
///``result`` is the local ``approval.respond`` answer or the peer's run-action receipt.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsApproveResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub approved: bool,
    pub result: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
}
///`GroupsAttachmentDownloadParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsAttachmentDownloadParams {
    pub attachment_id: ::std::string::String,
    pub event_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsAttachmentUploadParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsAttachmentUploadParams {
    pub data_base64: ::std::string::String,
    pub kind: ::std::string::String,
    pub mime: ::std::string::String,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
    pub upload_id: ::std::string::String,
}
///`GroupsCapabilitiesParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct GroupsCapabilitiesParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`GroupsCapabilitiesResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsCapabilitiesResult {
    pub authority_gateway_id: ::std::string::String,
    pub driver: bool,
    pub features: ::std::vec::Vec<::std::string::String>,
    pub max_log_limit: i64,
    pub methods: ::std::vec::Vec<::std::string::String>,
    pub persistent_process: bool,
    pub protocol_version: i64,
    pub room_link: RoomLinkStatus,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub seatable_profiles: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
/**``change_watcher._groups_changed_payload``: the rooms whose log, tasks or live status moved; absent
when something process-wide moved (every open room re-reads). ``broadcast_id`` names one broadcast: the
same frame reaches a window once per open socket, and a copy needs no second read.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct GroupsChangedPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub broadcast_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub room_ids: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`GroupsContextParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsContextParams {
    pub event_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub lead_member_id: ::std::option::Option<::std::string::String>,
    pub notes: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub purpose: ::std::string::String,
    pub room_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub routing: ::std::option::Option<GroupsContextParamsRouting>,
}
///`GroupsContextParamsRouting`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum GroupsContextParamsRouting {
    #[serde(rename = "everyone")]
    Everyone,
    #[serde(rename = "lead")]
    Lead,
    #[serde(rename = "auto")]
    Auto,
}
impl ::std::fmt::Display for GroupsContextParamsRouting {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Everyone => f.write_str("everyone"),
            Self::Lead => f.write_str("lead"),
            Self::Auto => f.write_str("auto"),
        }
    }
}
impl ::std::str::FromStr for GroupsContextParamsRouting {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "everyone" => Ok(Self::Everyone),
            "lead" => Ok(Self::Lead),
            "auto" => Ok(Self::Auto),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for GroupsContextParamsRouting {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for GroupsContextParamsRouting {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`GroupsContextResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsContextResult {
    pub context: RoomContext,
    pub event: RoomEvent,
}
///`GroupsContinueParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsContinueParams {
    pub discussion_event_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsContinueResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsContinueResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub continued: bool,
    pub event: RoomEvent,
}
///`GroupsCreateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsCreateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub authority_gateway_id: ::std::option::Option<::std::string::String>,
    pub members: ::std::vec::Vec<RoomMemberInput>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsCreateResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsCreateResult {
    pub room: Room,
}
///`GroupsDemoteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsDemoteParams {
    pub observed_epoch: i64,
    pub observed_gateway_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsDemoteResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsDemoteResult {
    pub authority_epoch: i64,
    pub authority_gateway_id: ::std::string::String,
    pub idempotent: bool,
    pub room_id: ::std::string::String,
}
///`GroupsDisbandParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsDisbandParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cancel_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsDisbandResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsDisbandResult {
    pub tombstone: RoomTombstone,
}
///`GroupsDiscardParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsDiscardParams {
    pub execution_generation: i64,
    pub member_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
    pub task_id: ::std::string::String,
}
///`GroupsDiscardResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsDiscardResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub discarded: bool,
    pub task: RoomTaskReceipt,
}
///`GroupsListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct GroupsListParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub include_disbanded: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub offset: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`GroupsListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsListResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub next_offset: ::std::option::Option<i64>,
    pub rooms: ::std::vec::Vec<Room>,
}
///`GroupsLogParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsLogParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub include_disbanded: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub since_seq: ::std::option::Option<i64>,
}
///``gateway/hosted_rooms.py::read_events`` page — also the ``page`` ``groups.replicate`` ingests.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsLogResult {
    pub authority: RoomAuthority,
    pub cursor: i64,
    pub events: ::std::vec::Vec<RoomEvent>,
    pub has_more: bool,
    pub latest_seq: i64,
}
///`GroupsPeerInviteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct GroupsPeerInviteParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub authority_epoch: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub authority_gateway_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub grant_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub home_install_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub member_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub room_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status_ttl_seconds: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ttl_seconds: ::std::option::Option<f64>,
}
///`GroupsPeerInviteResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsPeerInviteResult {
    pub catalog: RoomLinkCatalog,
    pub endpoint: RoomLinkEndpoint,
    pub grant: ::std::string::String,
    pub target_profile: ::std::string::String,
}
///`GroupsPeerRegisterParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsPeerRegisterParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cancellation_scope_id: ::std::option::Option<::std::string::String>,
    pub catalog: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    pub grant: ::std::string::String,
    pub member_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
    pub target_profile: ::std::string::String,
    pub target_url: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trace_id: ::std::option::Option<::std::string::String>,
}
///`GroupsPeerRegisterResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsPeerRegisterResult {
    pub mode: ::std::string::String,
    #[serde(default = "defaults::default_bool::<true>")]
    pub registered: bool,
    pub target_install_id: ::std::string::String,
    pub target_profile: ::std::string::String,
    pub transport_security: ::std::string::String,
}
///`GroupsPeerRevokeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsPeerRevokeParams {
    pub grant: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`GroupsPeerRevokeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsPeerRevokeResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub revoked: bool,
}
impl ::std::default::Default for GroupsPeerRevokeResult {
    fn default() -> Self {
        Self {
            revoked: defaults::default_bool::<true>(),
        }
    }
}
///`GroupsPromoteParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsPromoteParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsPromoteResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsPromoteResult {
    pub authority_epoch: i64,
    pub authority_gateway_id: ::std::string::String,
    pub claim_seq: i64,
    pub latest_seq: i64,
    pub previous_epoch: i64,
    pub previous_gateway_id: ::std::string::String,
    pub room_id: ::std::string::String,
}
///`GroupsRenameParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsRenameParams {
    pub event_id: ::std::string::String,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsRenameResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsRenameResult {
    pub room: Room,
}
///`GroupsReplicaStateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsReplicaStateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsReplicaStateResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsReplicaStateResult {
    pub authority: RoomAuthority,
    pub created_at: f64,
    pub event_bytes: i64,
    pub last_seq: i64,
    pub latest_seq: i64,
    pub members: ::std::vec::Vec<RoomMember>,
    pub name: ::std::string::String,
    pub room_id: ::std::string::String,
    pub updated_at: f64,
}
///`GroupsReplicateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsReplicateParams {
    pub members: ::std::vec::Vec<RoomMemberInput>,
    pub page: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
    pub room_name: ::std::string::String,
}
///`GroupsReplicateResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsReplicateResult {
    pub authority: RoomAuthority,
    pub caught_up: bool,
    pub ingested: i64,
    pub room_id: ::std::string::String,
    pub stored_seq: i64,
}
///`GroupsRetryParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsRetryParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub execution_generation: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub member_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
    pub task_id: ::std::string::String,
}
///`GroupsRetryResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsRetryResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub retried: bool,
    pub task: RoomTaskReceipt,
}
///`GroupsSendParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsSendParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub event_id: ::std::option::Option<::std::string::String>,
    pub payload: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsSendResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsSendResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub accepted: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub client_event_id: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::default_bool::<true>")]
    pub driver_started: bool,
    pub event: RoomEvent,
}
///`GroupsStateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsStateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub include_disbanded: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
/**``change_events``: this backend broadcasts ``groups.changed`` when the room moves, so a client's poll is
only a backstop (absent on older backends: keep polling at the old rate).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsStateResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub change_events: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context: ::std::option::Option<RoomContext>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub driver_status: ::std::option::Option<RoomDriverStatus>,
    pub room: Room,
}
///`GroupsStopParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsStopParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cancel_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub room_id: ::std::string::String,
}
///`GroupsStopResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct GroupsStopResult {
    pub cancelled: i64,
}
///`HandoffFailParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HandoffFailParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///``failed`` false when the watcher already claimed the row; ``state`` is what it is now.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HandoffFailResult {
    pub failed: bool,
    pub state: ::std::string::String,
}
///`HandoffRequestParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HandoffRequestParams {
    pub platform: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`HandoffRequestResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HandoffRequestResult {
    pub home_name: ::std::string::String,
    pub platform: ::std::string::String,
    pub queued: bool,
    pub session_key: ::std::string::String,
}
///``state`` is pending | running | completed | failed, or '' when nothing was requested.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HandoffStateResult {
    pub error: ::std::string::String,
    pub platform: ::std::string::String,
    pub state: ::std::string::String,
}
///`HeartbeatSnapshot`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct HeartbeatSnapshot {
    pub created_at: f64,
    pub fire_count: i64,
    pub interval_seconds: i64,
    pub last_fired_at: f64,
    pub prompt: ::std::string::String,
    pub status: ::std::string::String,
}
///`I18nCatalogParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct I18nCatalogParams {
    pub lang: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::i18n_catalog_params_surface")]
    pub surface: LocaleSurface,
}
/**``messages`` is ONLY the pack + user-overlay layer for that surface (flat dotted keys); the
client merges it over its bundled ``en``/``<lang>``. ``lang`` is the canonical id the request
resolved to (``pt-BR`` → ``pt-br``; an unknown id resolves to ``en`` with an empty layer).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct I18nCatalogResult {
    pub lang: ::std::string::String,
    pub messages: ::std::collections::HashMap<
        ::std::string::String,
        ::std::string::String,
    >,
    pub surface: LocaleSurface,
}
///`I18nLanguagesResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct I18nLanguagesResult {
    pub languages: ::std::vec::Vec<LanguageOption>,
}
/**``content_base64`` (or the ``data`` alias) carries the bytes; ``filename`` / ``ext`` only hint
the extension — magic bytes decide.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImageAttachBytesParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub content_base64: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub data: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ext: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub filename: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`ImageAttachParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImageAttachParams {
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`ImageDetachParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImageDetachParams {
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`ImageDetachResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImageDetachResult {
    pub count: i64,
    pub detached: bool,
}
///`ImageGenerateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImageGenerateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub aspect_ratio: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub max_bytes: ::std::option::Option<i64>,
    #[serde(default = "defaults::image_generate_params_probe")]
    pub probe: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for ImageGenerateParams {
    fn default() -> Self {
        Self {
            aspect_ratio: Default::default(),
            max_bytes: Default::default(),
            probe: defaults::image_generate_params_probe(),
            prompt: Default::default(),
        }
    }
}
/**``probe`` answers ``{available}`` alone; ``image_data`` (data URL) is omitted when the
download failed or exceeded ``max_bytes`` so callers fall back to ``image``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImageGenerateResult {
    pub available: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_data: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub success: ::std::option::Option<bool>,
}
///`ImageRenderParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImageRenderParams {
    pub cols: i64,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub graphics: bool,
    pub path: ::std::string::String,
    pub rows: i64,
    #[serde(default = "defaults::image_render_params_terminal")]
    pub terminal: ImageRenderParamsTerminal,
}
///`ImageRenderParamsTerminal`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ImageRenderParamsTerminal {
    #[serde(rename = "kitty")]
    Kitty,
    #[serde(rename = "unicode")]
    Unicode,
}
impl ::std::fmt::Display for ImageRenderParamsTerminal {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Kitty => f.write_str("kitty"),
            Self::Unicode => f.write_str("unicode"),
        }
    }
}
impl ::std::str::FromStr for ImageRenderParamsTerminal {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "kitty" => Ok(Self::Kitty),
            "unicode" => Ok(Self::Unicode),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ImageRenderParamsTerminal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ImageRenderParamsTerminal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ImageRenderParamsTerminal {
    fn default() -> Self {
        ImageRenderParamsTerminal::Unicode
    }
}
/**``mode`` follows ``display.inline_images``. ``kitty``: write ``transmit`` once, then paint
``placeholder`` rows in ``color``. ``unicode``: paint ``cells`` (``[tr,tg,tb,ta, br,bg,bb,ba]``)
as half-blocks. ``off``: inline images are disabled or the file is not a readable image.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ImageRenderResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cells: ::std::option::Option<
        ::std::vec::Vec<::std::vec::Vec<::std::vec::Vec<i64>>>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    pub mode: ImageRenderResultMode,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub placeholder: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rows: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub transmit: ::std::option::Option<::std::string::String>,
}
///`ImageRenderResultMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ImageRenderResultMode {
    #[serde(rename = "kitty")]
    Kitty,
    #[serde(rename = "unicode")]
    Unicode,
    #[serde(rename = "off")]
    Off,
}
impl ::std::fmt::Display for ImageRenderResultMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Kitty => f.write_str("kitty"),
            Self::Unicode => f.write_str("unicode"),
            Self::Off => f.write_str("off"),
        }
    }
}
impl ::std::str::FromStr for ImageRenderResultMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "kitty" => Ok(Self::Kitty),
            "unicode" => Ok(Self::Unicode),
            "off" => Ok(Self::Off),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ImageRenderResultMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ImageRenderResultMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``session_auto_continue._inflight_snapshot``: the live (or retained failed) turn a reconnecting
client rebuilds its bubbles from.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct InflightTurn {
    #[serde(default)]
    pub assistant: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub correction_offsets: ::std::option::Option<::std::vec::Vec<i64>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub corrections: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_kind: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_metadata: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_surface: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recoverable: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub streaming: bool,
    #[serde(default)]
    pub user: ::std::string::String,
}
///`InputDetectDropParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct InputDetectDropParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
}
/**``matched: false`` alone when the text is not a drop; an image drop is queued immediately
(``is_image`` + ``count``), a file drop only yields the ``text`` to insert.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct InputDetectDropResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub height: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub is_image: ::std::option::Option<bool>,
    pub matched: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub token_estimate: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub width: ::std::option::Option<i64>,
}
///`InsightsGetParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct InsightsGetParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub days: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`InsightsGetResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct InsightsGetResult {
    pub days: i64,
    pub messages: i64,
    pub sessions: i64,
}
///The slow steps of an install, as ids; the desktop catalog card words them in its own language.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum InstallPhase {
    #[serde(rename = "downloading")]
    Downloading,
    #[serde(rename = "python_packages")]
    PythonPackages,
    #[serde(rename = "loading_tools")]
    LoadingTools,
}
impl ::std::fmt::Display for InstallPhase {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Downloading => f.write_str("downloading"),
            Self::PythonPackages => f.write_str("python_packages"),
            Self::LoadingTools => f.write_str("loading_tools"),
        }
    }
}
impl ::std::str::FromStr for InstallPhase {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "downloading" => Ok(Self::Downloading),
            "python_packages" => Ok(Self::PythonPackages),
            "loading_tools" => Ok(Self::LoadingTools),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for InstallPhase {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for InstallPhase {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`InterruptStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum InterruptStatus {
    #[serde(rename = "interrupted")]
    Interrupted,
    #[serde(rename = "not_interrupted")]
    NotInterrupted,
}
impl ::std::fmt::Display for InterruptStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Interrupted => f.write_str("interrupted"),
            Self::NotInterrupted => f.write_str("not_interrupted"),
        }
    }
}
impl ::std::str::FromStr for InterruptStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "interrupted" => Ok(Self::Interrupted),
            "not_interrupted" => Ok(Self::NotInterrupted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for InterruptStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for InterruptStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`KanbanRunParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct KanbanRunParams {
    pub board: ::std::string::String,
    pub claim_lock: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub db: ::std::option::Option<::std::string::String>,
    pub run_id: i64,
    pub task_id: ::std::string::String,
}
///`KanbanRunResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct KanbanRunResult {
    pub receipt: AdmissionStatus,
    pub session_id: ::std::string::String,
}
/**``agent.i18n_languages.language_options`` row. ``source`` is ``bundled``, ``overlay`` or
``plugin:<name>`` — the highest layer that supplies the language. ``surfaces`` are the surfaces some
layer has strings for; a renderer leaves out a language it does not bundle and that lacks its surface,
since picking it would only show English.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LanguageOption {
    pub endonym: ::std::string::String,
    pub id: ::std::string::String,
    pub rtl: bool,
    pub source: ::std::string::String,
    pub surfaces: ::std::vec::Vec<LocaleSurface>,
}
///`LearningAxis`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LearningAxis {
    pub end: ::std::string::String,
    pub start: ::std::string::String,
}
///`LearningBucketRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LearningBucketRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub category: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    pub date: ::std::string::String,
    pub index: i64,
    pub label: ::std::string::String,
    pub memories: i64,
    pub nodes: ::std::vec::Vec<LearningNodeRow>,
    pub skills: i64,
    pub total: i64,
}
///`LearningDetailResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LearningDetailResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub content: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
}
///`LearningEditParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct LearningEditParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub content: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
/**``agent.learning_graph_render.render_graph`` projection; ``grid`` rows are lists of
``[text, styleKey, alpha?, hexOverride?]`` runs.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LearningFrame {
    pub date: ::std::string::String,
    pub grid: ::std::vec::Vec<::std::vec::Vec<::serde_json::Value>>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub labels: ::std::vec::Vec<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    pub reveal: f64,
    pub visible: i64,
}
///`LearningFramesParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct LearningFramesParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub frames: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rows: ::std::option::Option<i64>,
}
///`LearningFramesResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LearningFramesResult {
    pub axis: LearningAxis,
    pub buckets: ::std::vec::Vec<LearningBucketRow>,
    pub categories: ::std::vec::Vec<LearningLegendItem>,
    pub cols: i64,
    pub count: i64,
    pub frames: ::std::vec::Vec<LearningFrame>,
    pub legend: ::std::vec::Vec<LearningLegendItem>,
    pub rows: i64,
    pub summary: ::std::vec::Vec<::std::string::String>,
}
///`LearningLegendItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LearningLegendItem {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    pub glyph: ::std::string::String,
    pub label: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub style: ::std::option::Option<::std::string::String>,
}
///``agent.learning_mutations`` — ``ok: false`` carries the reason in ``message``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LearningMutationResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
}
///`LearningNodeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct LearningNodeParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
}
///`LearningNodeRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LearningNodeRow {
    pub body: ::std::string::String,
    #[serde(rename = "fullLabel")]
    pub full_label: ::std::string::String,
    pub glyph: ::std::string::String,
    pub id: ::std::string::String,
    pub label: ::std::string::String,
    pub meta: ::std::string::String,
    pub style: ::std::string::String,
}
///`LeaseHolder`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum LeaseHolder {
    #[serde(rename = "agent")]
    Agent,
    #[serde(rename = "human")]
    Human,
}
impl ::std::fmt::Display for LeaseHolder {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Agent => f.write_str("agent"),
            Self::Human => f.write_str("human"),
        }
    }
}
impl ::std::str::FromStr for LeaseHolder {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "agent" => Ok(Self::Agent),
            "human" => Ok(Self::Human),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for LeaseHolder {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LeaseHolder {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`LegacyPluginRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LegacyPluginRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub commands: ::std::option::Option<i64>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hooks: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub key: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tools: ::std::option::Option<i64>,
    pub version: ::std::string::String,
}
///`LiveSessionStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum LiveSessionStatus {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "starting")]
    Starting,
    #[serde(rename = "waiting")]
    Waiting,
    #[serde(rename = "working")]
    Working,
    #[serde(rename = "streaming")]
    Streaming,
    #[serde(rename = "resuming")]
    Resuming,
}
impl ::std::fmt::Display for LiveSessionStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Idle => f.write_str("idle"),
            Self::Starting => f.write_str("starting"),
            Self::Waiting => f.write_str("waiting"),
            Self::Working => f.write_str("working"),
            Self::Streaming => f.write_str("streaming"),
            Self::Resuming => f.write_str("resuming"),
        }
    }
}
impl ::std::str::FromStr for LiveSessionStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "idle" => Ok(Self::Idle),
            "starting" => Ok(Self::Starting),
            "waiting" => Ok(Self::Waiting),
            "working" => Ok(Self::Working),
            "streaming" => Ok(Self::Streaming),
            "resuming" => Ok(Self::Resuming),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for LiveSessionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LiveSessionStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Needs a ``template`` or ``instructions`` / ``input``; a live ``session_id`` lends its model.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct LlmOneshotParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub input: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub instructions: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub max_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub task: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub temperature: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub template: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub variables: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
}
///`LlmOneshotResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LlmOneshotResult {
    pub text: ::std::string::String,
}
///`LocaleSurface`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum LocaleSurface {
    #[serde(rename = "core")]
    Core,
    #[serde(rename = "tui")]
    Tui,
    #[serde(rename = "desktop")]
    Desktop,
}
impl ::std::fmt::Display for LocaleSurface {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Core => f.write_str("core"),
            Self::Tui => f.write_str("tui"),
            Self::Desktop => f.write_str("desktop"),
        }
    }
}
impl ::std::str::FromStr for LocaleSurface {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "core" => Ok(Self::Core),
            "tui" => Ok(Self::Tui),
            "desktop" => Ok(Self::Desktop),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for LocaleSurface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for LocaleSurface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``_safe_loop_snapshot`` — persisted LoopState fields, never its route.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct LoopSnapshot {
    pub awaiting_response: bool,
    pub created_at: f64,
    pub current_delay: f64,
    pub deferred_by_goal: bool,
    pub interval_seconds: f64,
    pub last_fired_at: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_stop_reason: ::std::option::Option<::std::string::String>,
    pub max_ticks: i64,
    pub mode: ::std::string::String,
    pub next_due_at: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub paused_reason: ::std::option::Option<::std::string::String>,
    pub prompt: ::std::string::String,
    pub status: ::std::string::String,
    pub ticks_fired: i64,
    pub times: i64,
    pub until: ::std::string::String,
}
/**``machine_kind`` is ``Spark``, ``Mac``, ``PC`` or ``computer``. ``nvidia_platform`` is
``products.nvidia_platform()``: ``rtx_spark``, ``dgx_spark``, ``discrete`` or null. ``locale`` is the OS
account's first UI language, null when the OS has none.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MachineFactsResult {
    pub has_nvidia_gpu: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub locale: ::std::option::Option<::std::string::String>,
    pub machine: MachineInfo,
    pub machine_kind: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nvidia_platform: ::std::option::Option<MachineFactsResultNvidiaPlatform>,
}
///`MachineFactsResultNvidiaPlatform`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum MachineFactsResultNvidiaPlatform {
    #[serde(rename = "rtx_spark")]
    RtxSpark,
    #[serde(rename = "dgx_spark")]
    DgxSpark,
    #[serde(rename = "discrete")]
    Discrete,
}
impl ::std::fmt::Display for MachineFactsResultNvidiaPlatform {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::RtxSpark => f.write_str("rtx_spark"),
            Self::DgxSpark => f.write_str("dgx_spark"),
            Self::Discrete => f.write_str("discrete"),
        }
    }
}
impl ::std::str::FromStr for MachineFactsResultNvidiaPlatform {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "rtx_spark" => Ok(Self::RtxSpark),
            "dgx_spark" => Ok(Self::DgxSpark),
            "discrete" => Ok(Self::Discrete),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for MachineFactsResultNvidiaPlatform {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for MachineFactsResultNvidiaPlatform {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Measured hardware; a key that was not measured is absent.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct MachineInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub container: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cpu_model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub gpu_class: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub native_arch: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os_family: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub os_release: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ram_gb: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub vendor: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub wsl: ::std::option::Option<bool>,
}
///`McpCatalogEntry`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpCatalogEntry {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub connector_slug: ::std::option::Option<::std::string::String>,
    pub description: ::std::string::String,
    pub enabled: bool,
    pub installed: bool,
    pub name: ::std::string::String,
    pub requires: ::std::vec::Vec<::std::string::String>,
    pub transport: ::std::string::String,
}
///`McpCatalogResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpCatalogResult {
    pub servers: ::std::vec::Vec<McpCatalogEntry>,
}
///`McpOauthCallbackParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpOauthCallbackParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub iss: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<::std::string::String>,
}
///`McpOauthCallbackResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpOauthCallbackResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///`McpOauthCancelResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpOauthCancelResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
}
///``session_id`` is the OAuth flow id returned by ``oauth.start`` (not a gateway session).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpOauthFlowParams {
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`McpOauthPollResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpOauthPollResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub auth_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    pub status: McpOauthPollStatus,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tools: ::std::option::Option<::std::vec::Vec<McpProbeTool>>,
}
///`McpOauthPollStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum McpOauthPollStatus {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "approved")]
    Approved,
    #[serde(rename = "error")]
    Error,
}
impl ::std::fmt::Display for McpOauthPollStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Pending => f.write_str("pending"),
            Self::Approved => f.write_str("approved"),
            Self::Error => f.write_str("error"),
        }
    }
}
impl ::std::str::FromStr for McpOauthPollStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "pending" => Ok(Self::Pending),
            "approved" => Ok(Self::Approved),
            "error" => Ok(Self::Error),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for McpOauthPollStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for McpOauthPollStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**With ``client_redirect_uri`` the CLIENT hosts the loopback and relays the code via
``mcp.servers.oauth.callback``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpOauthStartParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub client_redirect_uri: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`McpOauthStartResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpOauthStartResult {
    pub auth_url: ::std::string::String,
    pub flow: ::std::string::String,
    pub ok: bool,
    pub session_id: ::std::string::String,
}
///`McpProbeTool`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpProbeTool {
    pub description: ::std::string::String,
    pub name: ::std::string::String,
}
///`McpRuntimeStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum McpRuntimeStatus {
    #[serde(rename = "connected")]
    Connected,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "connecting")]
    Connecting,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "lazy")]
    Lazy,
    #[serde(rename = "configured")]
    Configured,
}
impl ::std::fmt::Display for McpRuntimeStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Connected => f.write_str("connected"),
            Self::Disabled => f.write_str("disabled"),
            Self::Connecting => f.write_str("connecting"),
            Self::Failed => f.write_str("failed"),
            Self::Lazy => f.write_str("lazy"),
            Self::Configured => f.write_str("configured"),
        }
    }
}
impl ::std::str::FromStr for McpRuntimeStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "connected" => Ok(Self::Connected),
            "disabled" => Ok(Self::Disabled),
            "connecting" => Ok(Self::Connecting),
            "failed" => Ok(Self::Failed),
            "lazy" => Ok(Self::Lazy),
            "configured" => Ok(Self::Configured),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for McpRuntimeStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for McpRuntimeStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`McpServerEntry`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServerEntry {
    #[serde(default = "defaults::default_bool::<true>")]
    pub enabled: bool,
    pub name: ::std::string::String,
    #[serde(default = "defaults::mcp_server_entry_transport")]
    pub transport: ::std::string::String,
}
///`McpServerNameParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServerNameParams {
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///Safe projection of ``tools.mcp_tool_discovery.get_mcp_status`` rows.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServerRuntimeRow {
    pub connected: bool,
    pub disabled: bool,
    pub name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub needs_auth: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plugin: ::std::option::Option<::std::string::String>,
    pub source: McpServerSource,
    pub status: McpRuntimeStatus,
    pub tools: i64,
    pub transport: ::std::string::String,
}
///`McpServerSource`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum McpServerSource {
    #[serde(rename = "config")]
    Config,
    #[serde(rename = "plugin")]
    Plugin,
}
impl ::std::fmt::Display for McpServerSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Config => f.write_str("config"),
            Self::Plugin => f.write_str("plugin"),
        }
    }
}
impl ::std::str::FromStr for McpServerSource {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "config" => Ok(Self::Config),
            "plugin" => Ok(Self::Plugin),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for McpServerSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for McpServerSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`McpServerStatus`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct McpServerStatus {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_count: ::std::option::Option<i64>,
}
///``tui_gateway/mcp_rpc_helpers.summarize_server`` — a server's config without secret values.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServerSummary {
    pub args: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub auth: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<::std::string::String>,
    pub enabled: bool,
    pub env: ::std::vec::Vec<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub oauth_tokens_present: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plugin: ::std::option::Option<::std::string::String>,
    pub source: McpServerSource,
    #[serde(default = "defaults::mcp_server_summary_tools")]
    pub tools: ::serde_json::Value,
    pub transport: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
}
/**``preset`` (catalog id) and/or ``config`` (url/command/args/env/headers/auth/tools); a
``bearer_token`` is written to the profile's .env, only the header template persists.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServersAddParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub bearer_token: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub config: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub preset: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`McpServersAddResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServersAddResult {
    pub name: ::std::string::String,
    pub ok: bool,
    pub server: McpServerSummary,
}
///`McpServersListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServersListResult {
    pub servers: ::std::vec::Vec<McpServerSummary>,
}
///`McpServersRemoveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServersRemoveResult {
    pub ok: bool,
    pub removed: bool,
}
///`McpServersSetApiKeyParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServersSetApiKeyParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub env_var: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub value: ::std::string::String,
}
///`McpServersSetApiKeyResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServersSetApiKeyResult {
    pub env_var: ::std::string::String,
    pub name: ::std::string::String,
    pub ok: bool,
    pub server: McpServerSummary,
}
///`McpServersStatusResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServersStatusResult {
    pub checked_at: i64,
    pub servers: ::std::vec::Vec<McpServerRuntimeRow>,
}
///``ok: false`` carries ``error``; ``prompts`` / ``resources`` are only counted on success.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct McpServersTestResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    pub oauth_needed: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub oauth_tokens_present: ::std::option::Option<bool>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompts: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resources: ::std::option::Option<i64>,
    pub tools: ::std::vec::Vec<McpProbeTool>,
}
/**``prompt_turn._complete_turn_payload`` / ``session_auto_continue._emit_terminal_turn_error`` /
``agent_callbacks._mirror_subagent_to_child`` (child watch mirror: ``text``, plus ``status`` for a completed child) /
``compute_host_bridge`` (``text`` + ``status``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MessageCompletePayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub billing: ::std::option::Option<BillingBlock>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_surface: ::std::option::Option<ErrorSurface>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub failure_reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub partial: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub paused: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub persisted_turn: ::std::option::Option<PersistedTurn>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recoverable: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rendered: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub response_previewed: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub response_reused: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub response_transformed: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<TurnStatus>,
    #[serde(default = "defaults::message_complete_payload_text")]
    pub text: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<Usage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub warning: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for MessageCompletePayload {
    fn default() -> Self {
        Self {
            billing: Default::default(),
            error: Default::default(),
            error_surface: Default::default(),
            failure_reason: Default::default(),
            partial: Default::default(),
            paused: Default::default(),
            persisted_turn: Default::default(),
            reasoning: Default::default(),
            recoverable: Default::default(),
            rendered: Default::default(),
            response_previewed: Default::default(),
            response_reused: Default::default(),
            response_transformed: Default::default(),
            status: Default::default(),
            text: defaults::message_complete_payload_text(),
            usage: Default::default(),
            warning: Default::default(),
        }
    }
}
/**``message.delta``. A session-authority local-viewer turn also publishes ``text: null``: the
reply segment boundary (the agent's ``stream_delta_callback(None)``, before tool lines) that
closes the classic CLI's reply box. Every other viewer ignores an empty chunk.

A prompt turn stamps ``turn_id`` + ``segment`` (interim seals before it) + ``offset`` (UTF-16 code
units of that segment already sent): a client drops a re-sent chunk it already applied.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MessageDeltaPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub offset: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rendered: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub segment: ::std::option::Option<i64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub verbose: ::std::option::Option<bool>,
}
///``prompt_turn._interim_assistant_cb`` / ``agent_callbacks`` interim_assistant_callback.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MessageInterimPayload {
    pub already_streamed: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub segment: ::std::option::Option<i64>,
    pub text: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_id: ::std::option::Option<::std::string::String>,
}
/**``row_id`` is ``messages.id``; a not-yet-persisted live message names ``newest_role`` instead.
``emoji`` null clears; the same emoji again retracts.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MessageReactParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub author: ::std::option::Option<ReactionAuthor>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub emoji: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub newest_role: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub row_id: ::std::option::Option<i64>,
    pub session_id: ::std::string::String,
}
///`MessageReactResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MessageReactResult {
    pub reactions: ::std::vec::Vec<MessageReaction>,
    pub row_id: i64,
}
/**One persisted reaction row (``MessageRepository.set_reaction``); ``seen`` is
stamped once announced.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MessageReaction {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub at: ::std::option::Option<f64>,
    pub author: ::std::string::String,
    pub emoji: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub seen: ::std::option::Option<bool>,
}
///``tools/react_to_message_tool.py``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MessageReactionPayload {
    pub reactions: ::std::vec::Vec<MessageReaction>,
    pub role: ::std::string::String,
    pub row_id: i64,
}
/**``message.start``. Empty from the TUI gateway's emitters and for an ordinary admission;
``gateway/session_authority._stamp_claim`` adds an automation admission's async-result card
(``session_automation.admission_display``: a background-process completion) and its model
text, so a viewer that did not submit the turn paints the same header the submitter would.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct MessageStartPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_kind: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub notification_category: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_id: ::std::option::Option<::std::string::String>,
}
///`MoaAggregatingPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MoaAggregatingPayload {
    pub aggregator: ::std::string::String,
}
///`MoaPhasePayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MoaPhasePayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub aggregator: ::std::option::Option<::std::string::String>,
    pub phase: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub refs_done: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub refs_total: ::std::option::Option<i64>,
}
///`MoaProgressPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MoaProgressPayload {
    pub label: ::std::string::String,
    pub refs_done: i64,
    pub refs_total: i64,
}
///``tool_progress._progress_moa_reference``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct MoaReferencePayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub index: ::std::option::Option<i64>,
    pub label: ::std::string::String,
    pub text: ::std::string::String,
}
///``hermes_cli/inventory.py::_apply_capabilities``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ModelCapabilities {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub can_disable_reasoning: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub daybreak: bool,
    pub fast: bool,
    pub reasoning: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub ultrafast: bool,
}
///`ModelDisconnectParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ModelDisconnectParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    pub slug: ::std::string::String,
}
///`ModelDisconnectResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ModelDisconnectResult {
    pub disconnected: bool,
    pub name: ::std::string::String,
    pub slug: ::std::string::String,
}
/**One ``hermes_cli/inventory.py::build_models_payload`` provider row (the union of every field
the builder sets; ``pricing_pending`` / ``free_tier_pending`` mark the cached-only path).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ModelOptionProvider {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub aliases: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub api_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub auth_type: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub authenticated: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub capabilities: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ModelCapabilities>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub featured_models: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub free_tier: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub free_tier_pending: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub free_tier_row: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub is_current: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub is_user_defined: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub key_env: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<ProviderLimit>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub models: ::std::vec::Vec<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_usage: ::std::option::Option<PlanUsage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pricing: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ModelPricing>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pricing_pending: ::std::option::Option<bool>,
    pub slug: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total_models: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unavailable_models: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<ProviderUsage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage_levels: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub warning: ::std::option::Option<::std::string::String>,
}
///`ModelOptionsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ModelOptionsParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub explicit_only: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub include_unconfigured: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub refresh: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///`ModelOptionsResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ModelOptionsResult {
    #[serde(default)]
    pub model: ::std::string::String,
    #[serde(default)]
    pub provider: ::std::string::String,
    pub providers: ::std::vec::Vec<ModelOptionProvider>,
}
/**``hermes_cli/inventory.py::_apply_pricing`` — formatted $/Mtok strings (``""`` unknown,
``"free"``); the sale fields are Nous Portal-only.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ModelPricing {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cache: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub discount_percent: ::std::option::Option<i64>,
    pub free: bool,
    pub input: ::std::string::String,
    pub output: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub was_input: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub was_output: ::std::option::Option<::std::string::String>,
}
///`ModelSaveKeyParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ModelSaveKeyParams {
    pub api_key: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    pub slug: ::std::string::String,
}
///`ModelSaveKeyResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ModelSaveKeyResult {
    pub provider: ModelOptionProvider,
}
///``tui_gateway/model_switch.py`` capability-refresh notice.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NoticePayload {
    pub message: ::std::string::String,
}
///`NotificationClearPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NotificationClearPayload {
    pub key: ::std::string::String,
}
/**``agent/credits_tracker.py::AgentNotice`` via notice_callback, and ``server._await_agent_ready``'s
slow-build notice. ``level``: info | warn | error | success; ``kind``: sticky | ttl | agent.
``detail``: the full text behind a short ``text`` (the low-disk auto-prune question): Desktop shows
it in the toast's expandable body, the Ink TUI prints it into the transcript.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NotificationShowPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub detail: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub key: ::std::option::Option<::std::string::String>,
    pub kind: ::std::string::String,
    pub level: ::std::string::String,
    pub text: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ttl_ms: ::std::option::Option<i64>,
}
///``agent.billing_usage.UsageBar``: one dollar bar (``topup`` has no cap, so total == remaining).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NousUsageBar {
    pub kind: NousUsageBarKind,
    pub remaining_usd: f64,
    #[serde(default)]
    pub spent_usd: f64,
    pub total_usd: f64,
}
///`NousUsageBarKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum NousUsageBarKind {
    #[serde(rename = "plan")]
    Plan,
    #[serde(rename = "topup")]
    Topup,
}
impl ::std::fmt::Display for NousUsageBarKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Plan => f.write_str("plan"),
            Self::Topup => f.write_str("topup"),
        }
    }
}
impl ::std::str::FromStr for NousUsageBarKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "plan" => Ok(Self::Plan),
            "topup" => Ok(Self::Topup),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for NousUsageBarKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for NousUsageBarKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``agent.billing_usage.UsageModel`` in numbers: the classic CLI's two-bar Nous balance block.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NousUsageDollars {
    pub available: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_bar: ::std::option::Option<NousUsageBar>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub renews_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub renews_display: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::nous_usage_dollars_status")]
    pub status: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subscription_remaining_usd: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub topup_bar: ::std::option::Option<NousUsageBar>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub topup_remaining_usd: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total_spendable_usd: ::std::option::Option<f64>,
}
///`OkResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OkResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub ok: bool,
}
impl ::std::default::Default for OkResult {
    fn default() -> Self {
        Self {
            ok: defaults::default_bool::<true>(),
        }
    }
}
/**A catalog plugin curated for the onboarding card (``onboarding: true``) that this OS runs.
``app_state`` is the pinned ``plugin.json`` declaration judged on this host; ``sentence`` names what
is missing (empty when present or unknown).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnboardingCatalogPlugin {
    pub app_state: CatalogAppState,
    pub description: ::std::string::String,
    pub name: ::std::string::String,
    pub platforms: ::std::vec::Vec<::std::string::String>,
    pub sentence: ::std::string::String,
    pub tier: CatalogTier,
    pub title: ::std::string::String,
}
/**``agent/onboarding_record.py::_transition``: the run ``run_id`` stopped being in progress.
``stored_session_id`` is its chat at the compression tip. ``done``: the first-task card was answered;
``skipped``: Skip setup; ``replaced``: a rerun opened a new run; ``deleted``: its chat was deleted.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnboardingEndedPayload {
    pub outcome: OnboardingOutcome,
    pub run_id: ::std::string::String,
    pub stored_session_id: ::std::string::String,
}
///`OnboardingFactsSource`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum OnboardingFactsSource {
    #[serde(rename = "local")]
    Local,
    #[serde(rename = "remote")]
    Remote,
}
impl ::std::fmt::Display for OnboardingFactsSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Local => f.write_str("local"),
            Self::Remote => f.write_str("remote"),
        }
    }
}
impl ::std::str::FromStr for OnboardingFactsSource {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "local" => Ok(Self::Local),
            "remote" => Ok(Self::Remote),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for OnboardingFactsSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for OnboardingFactsSource {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`OnboardingOutcome`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum OnboardingOutcome {
    #[serde(rename = "done")]
    Done,
    #[serde(rename = "skipped")]
    Skipped,
    #[serde(rename = "replaced")]
    Replaced,
    #[serde(rename = "deleted")]
    Deleted,
}
impl ::std::fmt::Display for OnboardingOutcome {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Done => f.write_str("done"),
            Self::Skipped => f.write_str("skipped"),
            Self::Replaced => f.write_str("replaced"),
            Self::Deleted => f.write_str("deleted"),
        }
    }
}
impl ::std::str::FromStr for OnboardingOutcome {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "done" => Ok(Self::Done),
            "skipped" => Ok(Self::Skipped),
            "replaced" => Ok(Self::Replaced),
            "deleted" => Ok(Self::Deleted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for OnboardingOutcome {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for OnboardingOutcome {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``run``: onboarding opens on this launch (root config ``onboarding.run``, else a machine that
never used Hermes). ``eligible``: this is the desktop's local backend and the welcome trial or a
configured provider can carry the first chat.
``session_id``: the stored id of the onboarding chat still in progress, so a relaunch reopens it;
``run_id``: that run's id, which ``onboarding.ended`` names.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnboardingRunStateResult {
    pub eligible: bool,
    pub run: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub run_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
/**``mark_profile_offered`` also latches ``onboarding.seen.profile_build_offered`` in the root config,
so the first chat after onboarding gets the plain intro instead of the profile offer.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnboardingSetRunParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub mark_profile_offered: bool,
    pub run: bool,
}
///`OnboardingSkipParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnboardingSkipParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`OnboardingSkipResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnboardingSkipResult {
    pub skipped: bool,
}
/**``rerun``: start a new onboarding chat even when one is in progress (Settings, Run onboarding
again; it never claims the welcome trial). ``fresh_launch``: the app's once-per-launch start; a run
the app was closed on does not count, so its chat is deleted and the run starts over.
``facts_source``: whether the backend runs on the user's own computer. ``locale``: the desktop's UI
language, preferred over the backend OS locale. ``assume_fresh``: as on ``onboarding.state``. A new
run on a first install claims the welcome trial before its chat exists; a failed claim is error
5079 and leaves no guest and no chat. A claim that is blocked (another install took the trial) with
no trial or provider to run on is error 5080 and opens no chat.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnboardingStartParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub assume_fresh: bool,
    #[serde(default = "defaults::onboarding_start_params_facts_source")]
    pub facts_source: OnboardingFactsSource,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub fresh_launch: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub locale: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub rerun: bool,
}
impl ::std::default::Default for OnboardingStartParams {
    fn default() -> Self {
        Self {
            assume_fresh: Default::default(),
            facts_source: defaults::onboarding_start_params_facts_source(),
            fresh_launch: Default::default(),
            locale: Default::default(),
            rerun: Default::default(),
        }
    }
}
/**``session_id`` is the runtime id the client attaches to; ``resumed`` is true when an onboarding
chat already in progress was reopened instead of a new one started. ``run_id`` names the run in
``onboarding.ended``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnboardingStartResult {
    pub resumed: bool,
    pub run_id: ::std::string::String,
    pub session_id: ::std::string::String,
    pub stored_session_id: ::std::string::String,
}
/**``assume_fresh``: the unpackaged desktop's ``--fresh-install`` launch; the backend treats this
machine as one that never used Hermes. Packaged builds never send it.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct OnboardingStateParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub assume_fresh: bool,
}
/**One unanswered server→client request (``server_requests.Request.snapshot``); the reconnecting
client re-delivers it to its request handlers.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OpenRequestEntry {
    pub id: ::std::string::String,
    pub method: ::std::string::String,
    pub params: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
}
///`OptionalProjectResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct OptionalProjectResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub project: ::std::option::Option<ProjectInfo>,
}
///``tools/focus_pane_tool.py``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PaneRevealPayload {
    pub pane: ::std::string::String,
}
///Client→server method params / server→client request params. Unknown keys are rejected.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Params(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for Params {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<Params>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: Params) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for Params {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`PasteCollapseParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PasteCollapseParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
}
///`PasteCollapseResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PasteCollapseResult {
    pub lines: i64,
    pub path: ::std::string::String,
    pub placeholder: ::std::string::String,
}
///`PaymentMethodKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PaymentMethodKind {
    #[serde(rename = "card")]
    Card,
    #[serde(rename = "link")]
    Link,
    #[serde(rename = "unknown")]
    Unknown,
}
impl ::std::fmt::Display for PaymentMethodKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Card => f.write_str("card"),
            Self::Link => f.write_str("link"),
            Self::Unknown => f.write_str("unknown"),
        }
    }
}
impl ::std::str::FromStr for PaymentMethodKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "card" => Ok(Self::Card),
            "link" => Ok(Self::Link),
            "unknown" => Ok(Self::Unknown),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PaymentMethodKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PaymentMethodKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**Host ``path`` or base64 ``content_base64`` / ``data``; ``first_page`` / ``last_page`` bound the
render (per-call page cap enforced server-side).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PdfAttachParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub content_base64: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub data: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub filename: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub first_page: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_page: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`PdfAttachResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PdfAttachResult {
    pub attached: bool,
    pub count: i64,
    pub filename: ::std::string::String,
    pub pages: ::std::vec::Vec<PdfPage>,
    pub pages_attached: i64,
    pub text: ::std::string::String,
}
///`PdfPage`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PdfPage {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub height: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    pub page: i64,
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub token_estimate: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub width: ::std::option::Option<i64>,
}
///`PeerRouteStatus`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PeerRouteStatus {
    pub member_id: ::std::string::String,
    pub room_id: ::std::string::String,
    pub status: ::std::string::String,
}
/**One unresolved ``tools/approval.py`` gateway queue entry as ``server._approval_request_payload``
renders it (command redacted; ``choices`` precomputed). The key set is owned by the approval tool.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PendingApproval {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub allow_permanent: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub allow_session: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub choices: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pattern_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pattern_keys: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub request_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub smart_denied: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_name: ::std::option::Option<::std::string::String>,
}
/**Committed SQLite row addresses for the agent's current-turn suffix. Missing ids are
unproven, never negative acknowledgements. ``complete`` permits retiring the whole local
turn only when the original turn boundary, every row and final body are still accounted
for; compaction, redirects and partial writes conservatively leave it false. Row ids are
scoped to the owning profile's store, as in ``SessionMessage.row_id``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PersistedTurn {
    pub complete: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub final_assistant_row_id: ::std::option::Option<i64>,
    pub row_ids: ::std::vec::Vec<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submission_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub user_row_id: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub user_row_ids: ::std::option::Option<::std::vec::Vec<i64>>,
}
///`PetCancelParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PetCancelParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub token: ::std::option::Option<::std::string::String>,
}
///`PetCancelResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetCancelResult {
    pub ok: bool,
}
///``graphics`` opts into the kitty payload when the TTY speaks it; ``cols`` overrides the width.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetCellsParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub graphics: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::pet_cells_params_terminal")]
    pub terminal: PetCellsParamsTerminal,
}
impl ::std::default::Default for PetCellsParams {
    fn default() -> Self {
        Self {
            cols: Default::default(),
            graphics: Default::default(),
            profile: Default::default(),
            state: Default::default(),
            terminal: defaults::pet_cells_params_terminal(),
        }
    }
}
///`PetCellsParamsTerminal`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PetCellsParamsTerminal {
    #[serde(rename = "kitty")]
    Kitty,
    #[serde(rename = "unicode")]
    Unicode,
}
impl ::std::fmt::Display for PetCellsParamsTerminal {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Kitty => f.write_str("kitty"),
            Self::Unicode => f.write_str("unicode"),
        }
    }
}
impl ::std::str::FromStr for PetCellsParamsTerminal {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "kitty" => Ok(Self::Kitty),
            "unicode" => Ok(Self::Unicode),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PetCellsParamsTerminal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PetCellsParamsTerminal {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for PetCellsParamsTerminal {
    fn default() -> Self {
        PetCellsParamsTerminal::Unicode
    }
}
/**Unicode: ``frames`` is frame → row → cell ``[tr,tg,tb,ta, br,bg,bb,ba]``; kitty (``graphics``
set): ``frames`` are transmit escapes and ``placeholder`` the text grid.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetCellsResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    #[serde(
        rename = "displayName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_name: ::std::option::Option<::std::string::String>,
    pub enabled: bool,
    #[serde(rename = "frameMs", skip_serializing_if = "::std::option::Option::is_none")]
    pub frame_ms: ::std::option::Option<f64>,
    #[serde(default = "defaults::pet_cells_result_frames")]
    pub frames: PetCellsResultFrames,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub graphics: ::std::option::Option<::std::string::String>,
    #[serde(rename = "imageId", skip_serializing_if = "::std::option::Option::is_none")]
    pub image_id: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub placeholder: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rows: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scale: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub slug: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<::std::string::String>,
}
///`PetCellsResultFrames`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum PetCellsResultFrames {
    Variant0(::std::vec::Vec<::std::vec::Vec<::std::vec::Vec<::std::vec::Vec<i64>>>>),
    Variant1(::std::vec::Vec<::std::string::String>),
    Variant2,
}
impl ::std::default::Default for PetCellsResultFrames {
    fn default() -> Self {
        PetCellsResultFrames::Variant2
    }
}
impl ::std::convert::From<
    ::std::vec::Vec<::std::vec::Vec<::std::vec::Vec<::std::vec::Vec<i64>>>>,
> for PetCellsResultFrames {
    fn from(
        value: ::std::vec::Vec<::std::vec::Vec<::std::vec::Vec<::std::vec::Vec<i64>>>>,
    ) -> Self {
        Self::Variant0(value)
    }
}
impl ::std::convert::From<::std::vec::Vec<::std::string::String>>
for PetCellsResultFrames {
    fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
        Self::Variant1(value)
    }
}
///``change_watcher._pet_changed_payload`` — ``pet.info.meta``-shaped; ``{enabled: false}`` when off.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetChangedPayload {
    #[serde(
        rename = "displayName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_name: ::std::option::Option<::std::string::String>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scale: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub slug: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "spritesheetRevision",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spritesheet_revision: ::std::option::Option<::std::string::String>,
}
///`PetDraft`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetDraft {
    #[serde(rename = "dataUri")]
    pub data_uri: ::std::string::String,
    pub index: i64,
}
///`PetExportResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetExportResult {
    pub filename: ::std::string::String,
    pub ok: bool,
    #[serde(rename = "zipBase64")]
    pub zip_base64: ::std::string::String,
}
///`PetGalleryEntry`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetGalleryEntry {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub curated: ::std::option::Option<bool>,
    #[serde(rename = "displayName")]
    pub display_name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub generated: bool,
    pub installed: bool,
    pub slug: ::std::string::String,
    #[serde(rename = "spritesheetUrl", default)]
    pub spritesheet_url: ::std::string::String,
}
///`PetGalleryParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PetGalleryParams {
    #[serde(rename = "localOnly", default)]
    pub local_only: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`PetGalleryResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetGalleryResult {
    #[serde(default)]
    pub active: ::std::string::String,
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub pets: ::std::vec::Vec<PetGalleryEntry>,
}
///``agent/pet/generate/imagegen.py::list_sprite_providers`` row.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetGenProvider {
    pub default: bool,
    pub label: ::std::string::String,
    pub name: ::std::string::String,
}
///``prompt`` or a ``referenceImage`` data URL is required (the handler answers 4004 without one).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PetGenerateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "referenceImage",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub reference_image: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub style: ::std::option::Option<::std::string::String>,
}
///``methods_session`` pet.generate: token-only init frame, then one per draft.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetGenerateProgressPayload {
    pub count: i64,
    #[serde(rename = "dataUri", skip_serializing_if = "::std::option::Option::is_none")]
    pub data_uri: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub index: ::std::option::Option<i64>,
    pub token: ::std::string::String,
}
///`PetGenerateResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetGenerateResult {
    pub drafts: ::std::vec::Vec<PetDraft>,
    pub ok: bool,
    pub token: ::std::string::String,
}
///`PetGenerateStatusResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetGenerateStatusResult {
    pub available: bool,
    pub providers: ::std::vec::Vec<PetGenProvider>,
}
///`PetHatchParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetHatchParams {
    #[serde(
        rename = "cancelToken",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub cancel_token: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub index: ::std::option::Option<i64>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub style: ::std::option::Option<::std::string::String>,
    pub token: ::std::string::String,
}
///``methods_session`` pet.hatch ``_on_progress``: ``{event, detail}`` or the parsed row form.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetHatchProgressPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub detail: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub done: ::std::option::Option<::std::string::String>,
    pub event: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub state: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<::std::string::String>,
}
///The hatched pet is installed but NOT active (``pet.select`` adopts, ``pet.remove`` discards).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetHatchResult {
    #[serde(rename = "displayName")]
    pub display_name: ::std::string::String,
    pub ok: bool,
    pub pet: PetSpritePayload,
    pub slug: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub warnings: ::std::vec::Vec<::serde_json::Value>,
}
///`PetInfoMetaResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetInfoMetaResult {
    #[serde(
        rename = "displayName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_name: ::std::option::Option<::std::string::String>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scale: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub slug: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "spritesheetRevision",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spritesheet_revision: ::std::option::Option<::std::string::String>,
}
///``knownRevision``: the spritesheet revision the caller already holds (send-once bytes).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PetInfoParams {
    #[serde(
        rename = "knownRevision",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub known_revision: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
/**``server._pet_sprite_payload`` behind ``enabled``; every sprite field is absent when the pet
display is off, ``spritesheetBase64`` is elided when ``spritesheetUnchanged``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetInfoResult {
    #[serde(
        rename = "displayName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_name: ::std::option::Option<::std::string::String>,
    pub enabled: bool,
    #[serde(rename = "frameH", skip_serializing_if = "::std::option::Option::is_none")]
    pub frame_h: ::std::option::Option<i64>,
    #[serde(rename = "frameW", skip_serializing_if = "::std::option::Option::is_none")]
    pub frame_w: ::std::option::Option<i64>,
    #[serde(
        rename = "framesByRow",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub frames_by_row: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, i64>,
    >,
    #[serde(
        rename = "framesByState",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub frames_by_state: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, i64>,
    >,
    #[serde(
        rename = "framesPerState",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub frames_per_state: ::std::option::Option<i64>,
    #[serde(rename = "loopMs", skip_serializing_if = "::std::option::Option::is_none")]
    pub loop_ms: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mime: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scale: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub slug: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "spritesheetBase64",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spritesheet_base64: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "spritesheetRevision",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spritesheet_revision: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "spritesheetUnchanged",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spritesheet_unchanged: ::std::option::Option<bool>,
    #[serde(
        rename = "stateRows",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state_rows: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`PetRenameParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetRenameParams {
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub slug: ::std::string::String,
}
///`PetScaleParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetScaleParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::pet_scale_params_scale")]
    pub scale: ::serde_json::Value,
}
impl ::std::default::Default for PetScaleParams {
    fn default() -> Self {
        Self {
            profile: Default::default(),
            scale: defaults::pet_scale_params_scale(),
        }
    }
}
///`PetScaleResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetScaleResult {
    pub ok: bool,
    pub scale: f64,
}
///`PetSlugParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetSlugParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub slug: ::std::string::String,
}
///`PetSlugResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetSlugResult {
    #[serde(
        rename = "displayName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_name: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    pub slug: ::std::string::String,
}
///`PetSpritePayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PetSpritePayload {
    #[serde(
        rename = "displayName",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub display_name: ::std::option::Option<::std::string::String>,
    #[serde(rename = "frameH", skip_serializing_if = "::std::option::Option::is_none")]
    pub frame_h: ::std::option::Option<i64>,
    #[serde(rename = "frameW", skip_serializing_if = "::std::option::Option::is_none")]
    pub frame_w: ::std::option::Option<i64>,
    #[serde(
        rename = "framesByRow",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub frames_by_row: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, i64>,
    >,
    #[serde(
        rename = "framesByState",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub frames_by_state: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, i64>,
    >,
    #[serde(
        rename = "framesPerState",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub frames_per_state: ::std::option::Option<i64>,
    #[serde(rename = "loopMs", skip_serializing_if = "::std::option::Option::is_none")]
    pub loop_ms: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mime: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scale: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub slug: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "spritesheetBase64",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spritesheet_base64: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "spritesheetRevision",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub spritesheet_revision: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "stateRows",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub state_rows: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///``url``: spritesheet source for a not-yet-installed pet.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetThumbParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub slug: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
}
///`PetThumbResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PetThumbResult {
    #[serde(rename = "dataUri", skip_serializing_if = "::std::option::Option::is_none")]
    pub data_uri: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    pub slug: ::std::string::String,
}
///`PingParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PingParams(pub ::serde_json::Map<::std::string::String, ::serde_json::Value>);
impl ::std::ops::Deref for PingParams {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<PingParams>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: PingParams) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for PingParams {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`PingResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PingResult {
    pub pong: bool,
}
///``gateway/session_usage.py::plan_gauge``: a window plan's allowance for the status bar.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PlanGauge {
    pub id: ::std::string::String,
    pub label: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resets_at_ms: ::std::option::Option<i64>,
    pub used_bp: i64,
}
///``hermes_cli/model_picker_usage.py::PickerUsage.to_payload`` — usage-window plan chrome.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PlanUsage {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credits_pay: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub featured_model_ids: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub gauges: ::std::vec::Vec<PlanUsageGauge>,
    pub kind: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub paused_reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub subscription_model_ids: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub top_tier_model_ids: ::std::vec::Vec<::std::string::String>,
}
/**One server allowance on ``ModelOptionProvider.plan_usage``, in the server's order. ``label`` is the
server's id (``day`` / ``week`` / ``month`` / ``top_tier`` have client words; any other id shows
``title``). ``scope``: which models a full one stops (``all`` / ``top_tier``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PlanUsageGauge {
    pub label: ::std::string::String,
    pub left_fraction: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resets_at_ms: ::std::option::Option<i64>,
    #[serde(default = "defaults::plan_usage_gauge_scope")]
    pub scope: ::std::string::String,
    pub style: ::std::string::String,
    #[serde(default)]
    pub title: ::std::string::String,
}
/**What a plugin loaded mid-run does NOW vs later (``hermes_cli.plugins_activation``). ``activated_now``
kinds (``{kind: [names]}``): ``gateway_commands`` (slash names), ``locales`` (``<lang>.<surface>``
language-pack layers), ``gateway_transforms`` / ``hooks`` (hook
names), ``callbacks`` (platforms / ``slack:<action_id>``) — live in the running gateway once it reloaded
(``gateway_reloaded``). ``live_now``: the plugin's MCP servers (connected, with their tools, or the
error) and skills, usable in every open chat of the profile from its next turn — the chats also get a
note listing them. ``deferred`` kinds: ``tools`` (Python tool names) and ``prompt`` (section ids)
apply from the next session. ``missing_dependencies``: the plugin's declared Python requirements a
running process cannot import (installed after it booted, or never); ``missing_in`` names which
processes (``gateway``, ``backend`` = the Desktop / dashboard process) — only restarting them loads them.
``activated_now.provider``: a model-provider plugin whose current tree serves new sessions. ``load_error``: a
model-provider plugin's updated tree failed to import (the previous version keeps serving).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginActivation {
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub activated_now: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub deferred: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
    pub key: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub live_now: ::std::option::Option<PluginLiveNow>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub load_error: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub missing_dependencies: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub missing_in: ::std::vec::Vec<PluginRestartTarget>,
    pub name: ::std::string::String,
}
///`PluginCardDirectivePayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginCardDirectivePayload {
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub attrs: ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    pub name: ::std::string::String,
}
///``gateway.session_completion_notes`` after a plugin card's note row committed.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginCardPayload {
    pub card_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub directive: ::std::option::Option<PluginCardDirectivePayload>,
    pub plugin_id: ::std::string::String,
    pub text: ::std::string::String,
}
///The fields an install needs: the same ones the embedded catalog picker posts on a pick.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginCatalogLookupEntry {
    pub name: ::std::string::String,
    pub repo: ::std::string::String,
    pub sha: ::std::string::String,
    pub subdir: ::std::string::String,
    #[serde(default = "defaults::plugin_catalog_lookup_entry_tier")]
    pub tier: ::std::string::String,
}
///`PluginCatalogLookupParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginCatalogLookupParams {
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
/**``found`` carries ``entry``. ``unknown`` covers a name the catalog doesn't list and one it removed;
``unavailable`` means neither the live catalog nor the in-tree fallback could be read.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginCatalogLookupResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub entry: ::std::option::Option<PluginCatalogLookupEntry>,
    pub status: PluginCatalogLookupStatus,
}
///`PluginCatalogLookupStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PluginCatalogLookupStatus {
    #[serde(rename = "found")]
    Found,
    #[serde(rename = "invalid_name")]
    InvalidName,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "unavailable")]
    Unavailable,
}
impl ::std::fmt::Display for PluginCatalogLookupStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Found => f.write_str("found"),
            Self::InvalidName => f.write_str("invalid_name"),
            Self::Unknown => f.write_str("unknown"),
            Self::Unavailable => f.write_str("unavailable"),
        }
    }
}
impl ::std::str::FromStr for PluginCatalogLookupStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "found" => Ok(Self::Found),
            "invalid_name" => Ok(Self::InvalidName),
            "unknown" => Ok(Self::Unknown),
            "unavailable" => Ok(Self::Unavailable),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PluginCatalogLookupStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PluginCatalogLookupStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`PluginLiveNow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PluginLiveNow {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub mcp_servers: ::std::vec::Vec<PluginLiveServer>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub skills: ::std::vec::Vec<PluginLiveSkill>,
}
///One plugin MCP server connected at activation: its callable tool names, or the reason it did not connect.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginLiveServer {
    pub connected: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub tools: ::std::vec::Vec<::std::string::String>,
}
///One plugin skill usable now through ``skill_view`` (qualified ``<plugin>:<skill>``).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginLiveSkill {
    #[serde(default)]
    pub description: ::std::string::String,
    pub name: ::std::string::String,
}
///`PluginRestartTarget`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PluginRestartTarget {
    #[serde(rename = "gateway")]
    Gateway,
    #[serde(rename = "backend")]
    Backend,
}
impl ::std::fmt::Display for PluginRestartTarget {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Gateway => f.write_str("gateway"),
            Self::Backend => f.write_str("backend"),
        }
    }
}
impl ::std::str::FromStr for PluginRestartTarget {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "gateway" => Ok(Self::Gateway),
            "backend" => Ok(Self::Backend),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PluginRestartTarget {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PluginRestartTarget {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**Open: the plugin's handler owns every other key. ``session_id`` names the session the call
acts in and passes that session's authorization first.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PluginRpcParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///One security-scan finding (``hermes_cli.plugins_install_scan``) on a plugin tree the scan blocked.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginScanFinding {
    pub category: ::std::string::String,
    pub description: ::std::string::String,
    pub file: ::std::string::String,
    pub line: i64,
    pub pattern_id: ::std::string::String,
    pub severity: ::std::string::String,
}
///`PluginServerRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginServerRow {
    pub name: ::std::string::String,
    pub sentence: ::std::string::String,
    pub state: PluginServerState,
}
///`PluginServerState`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PluginServerState {
    #[serde(rename = "connected")]
    Connected,
    #[serde(rename = "app_not_running")]
    AppNotRunning,
    #[serde(rename = "hermes_not_connected")]
    HermesNotConnected,
    #[serde(rename = "endpoint_unavailable")]
    EndpointUnavailable,
    #[serde(rename = "no_interactive_session")]
    NoInteractiveSession,
    #[serde(rename = "version_too_old")]
    VersionTooOld,
    #[serde(rename = "missing_app")]
    MissingApp,
    #[serde(rename = "unsupported_gpu")]
    UnsupportedGpu,
    #[serde(rename = "unknown")]
    Unknown,
}
impl ::std::fmt::Display for PluginServerState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Connected => f.write_str("connected"),
            Self::AppNotRunning => f.write_str("app_not_running"),
            Self::HermesNotConnected => f.write_str("hermes_not_connected"),
            Self::EndpointUnavailable => f.write_str("endpoint_unavailable"),
            Self::NoInteractiveSession => f.write_str("no_interactive_session"),
            Self::VersionTooOld => f.write_str("version_too_old"),
            Self::MissingApp => f.write_str("missing_app"),
            Self::UnsupportedGpu => f.write_str("unsupported_gpu"),
            Self::Unknown => f.write_str("unknown"),
        }
    }
}
impl ::std::str::FromStr for PluginServerState {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "connected" => Ok(Self::Connected),
            "app_not_running" => Ok(Self::AppNotRunning),
            "hermes_not_connected" => Ok(Self::HermesNotConnected),
            "endpoint_unavailable" => Ok(Self::EndpointUnavailable),
            "no_interactive_session" => Ok(Self::NoInteractiveSession),
            "version_too_old" => Ok(Self::VersionTooOld),
            "missing_app" => Ok(Self::MissingApp),
            "unsupported_gpu" => Ok(Self::UnsupportedGpu),
            "unknown" => Ok(Self::Unknown),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PluginServerState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PluginServerState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**One ``config_schema`` key of a plugin manifest, rendered by the Plugins hub
(``hermes_cli.plugins_settings.plugin_settings_fields``). ``secret`` fields carry no value: ``env``
names the ``.env`` variable and ``has_value`` whether it is set.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginSettingField {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub choices: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(default = "defaults::plugin_setting_field_default")]
    pub default: ::serde_json::Value,
    pub description: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub env: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub has_value: ::std::option::Option<bool>,
    pub key: ::std::string::String,
    pub label: ::std::string::String,
    pub required: bool,
    #[serde(rename = "type")]
    pub type_: PluginSettingFieldType,
    #[serde(default = "defaults::plugin_setting_field_value")]
    pub value: ::serde_json::Value,
}
///`PluginSettingFieldType`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PluginSettingFieldType {
    #[serde(rename = "string")]
    String,
    #[serde(rename = "number")]
    Number,
    #[serde(rename = "boolean")]
    Boolean,
    #[serde(rename = "enum")]
    Enum,
    #[serde(rename = "secret")]
    Secret,
    #[serde(rename = "json")]
    Json,
}
impl ::std::fmt::Display for PluginSettingFieldType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::String => f.write_str("string"),
            Self::Number => f.write_str("number"),
            Self::Boolean => f.write_str("boolean"),
            Self::Enum => f.write_str("enum"),
            Self::Secret => f.write_str("secret"),
            Self::Json => f.write_str("json"),
        }
    }
}
impl ::std::str::FromStr for PluginSettingFieldType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "string" => Ok(Self::String),
            "number" => Ok(Self::Number),
            "boolean" => Ok(Self::Boolean),
            "enum" => Ok(Self::Enum),
            "secret" => Ok(Self::Secret),
            "json" => Ok(Self::Json),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PluginSettingFieldType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PluginSettingFieldType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`PluginToolsetRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginToolsetRow {
    pub description: ::std::string::String,
    pub key: ::std::string::String,
    pub label: ::std::string::String,
}
/**One plugin ``update_all`` tried. ``needs_review``: nothing changed because the update widens the
plugin or its scan returned caution; the plugin's own ``update`` walks that review.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginUpdateAllRow {
    #[serde(default)]
    pub detail: ::std::string::String,
    pub name: ::std::string::String,
    pub status: PluginUpdateAllStatus,
}
///`PluginUpdateAllSkip`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginUpdateAllSkip {
    pub name: ::std::string::String,
    pub reason: ::std::string::String,
}
///`PluginUpdateAllStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PluginUpdateAllStatus {
    #[serde(rename = "updated")]
    Updated,
    #[serde(rename = "current")]
    Current,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "needs_review")]
    NeedsReview,
}
impl ::std::fmt::Display for PluginUpdateAllStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Updated => f.write_str("updated"),
            Self::Current => f.write_str("current"),
            Self::Failed => f.write_str("failed"),
            Self::NeedsReview => f.write_str("needs_review"),
        }
    }
}
impl ::std::str::FromStr for PluginUpdateAllStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "updated" => Ok(Self::Updated),
            "current" => Ok(Self::Current),
            "failed" => Ok(Self::Failed),
            "needs_review" => Ok(Self::NeedsReview),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PluginUpdateAllStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PluginUpdateAllStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`PluginsAction`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PluginsAction {
    #[serde(rename = "list")]
    List,
    #[serde(rename = "toggle")]
    Toggle,
    #[serde(rename = "install")]
    Install,
    #[serde(rename = "inspect")]
    Inspect,
    #[serde(rename = "install_desktop")]
    InstallDesktop,
    #[serde(rename = "remove_desktop")]
    RemoveDesktop,
    #[serde(rename = "update")]
    Update,
    #[serde(rename = "remove")]
    Remove,
    #[serde(rename = "settings")]
    Settings,
    #[serde(rename = "onboarding")]
    Onboarding,
    #[serde(rename = "presence")]
    Presence,
    #[serde(rename = "update_all")]
    UpdateAll,
    #[serde(rename = "auto_update")]
    AutoUpdate,
}
impl ::std::fmt::Display for PluginsAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::List => f.write_str("list"),
            Self::Toggle => f.write_str("toggle"),
            Self::Install => f.write_str("install"),
            Self::Inspect => f.write_str("inspect"),
            Self::InstallDesktop => f.write_str("install_desktop"),
            Self::RemoveDesktop => f.write_str("remove_desktop"),
            Self::Update => f.write_str("update"),
            Self::Remove => f.write_str("remove"),
            Self::Settings => f.write_str("settings"),
            Self::Onboarding => f.write_str("onboarding"),
            Self::Presence => f.write_str("presence"),
            Self::UpdateAll => f.write_str("update_all"),
            Self::AutoUpdate => f.write_str("auto_update"),
        }
    }
}
impl ::std::str::FromStr for PluginsAction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "list" => Ok(Self::List),
            "toggle" => Ok(Self::Toggle),
            "install" => Ok(Self::Install),
            "inspect" => Ok(Self::Inspect),
            "install_desktop" => Ok(Self::InstallDesktop),
            "remove_desktop" => Ok(Self::RemoveDesktop),
            "update" => Ok(Self::Update),
            "remove" => Ok(Self::Remove),
            "settings" => Ok(Self::Settings),
            "onboarding" => Ok(Self::Onboarding),
            "presence" => Ok(Self::Presence),
            "update_all" => Ok(Self::UpdateAll),
            "auto_update" => Ok(Self::AutoUpdate),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PluginsAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PluginsAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`PluginsListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PluginsListParams(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for PluginsListParams {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<PluginsListParams>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: PluginsListParams) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for PluginsListParams {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`PluginsListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginsListResult {
    pub plugins: ::std::vec::Vec<LegacyPluginRow>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portable_mcp_servers: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub toolsets: ::std::option::Option<::std::vec::Vec<PluginToolsetRow>>,
}
/**``toggle``: ``key``/``name`` + ``enable``; ``install``: ``identifier``/``repo`` or ``catalog_name``
(+ ``force``, ``enable``, ``ref``, ``inspected_sha`` = the commit ``inspect`` read: a custom source with no
``ref`` whose branch moved since is refused); ``inspect``: ``identifier``/``repo`` or ``catalog_name``;
``install_desktop``: ``identifier``/``repo`` (any source ``install`` takes) or ``catalog_name``, always
with ``ref`` (the commit ``inspect`` read and the dialog showed; another commit is refused) (+ ``force``) — the desktop half onto
the host that serves this client; ``remove_desktop``: ``name``
(+ ``force`` for a package's own half); ``update``: ``name`` (+ ``accept_capabilities`` to apply a re-pin
that widened the plugin after the user confirmed the ``delta``, + ``force`` to apply an update whose
security scan returned caution after the user saw the findings); ``remove``: ``name`` (user installs only);
``settings``: ``key`` + ``values`` (``{setting_key: value}``, non-secret schema keys only);
``presence``: ``names`` (catalog names, answered in that order); ``update_all``: no fields;
``auto_update``: ``enable`` to set ``plugins.auto_apply`` (omit to read it).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PluginsManageParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub accept_capabilities: ::std::option::Option<bool>,
    #[serde(default = "defaults::plugins_manage_params_action")]
    pub action: PluginsAction,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub catalog_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enable: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub force: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub identifier: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub inspected_sha: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub names: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(rename = "ref", skip_serializing_if = "::std::option::Option::is_none")]
    pub ref_: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub repo: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub values: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
}
impl ::std::default::Default for PluginsManageParams {
    fn default() -> Self {
        Self {
            accept_capabilities: Default::default(),
            action: defaults::plugins_manage_params_action(),
            catalog_name: Default::default(),
            enable: Default::default(),
            force: Default::default(),
            identifier: Default::default(),
            inspected_sha: Default::default(),
            key: Default::default(),
            name: Default::default(),
            names: Default::default(),
            profile: Default::default(),
            ref_: Default::default(),
            repo: Default::default(),
            values: Default::default(),
        }
    }
}
/**``list`` → ``plugins`` + counts; ``toggle`` → ``ok``/``unchanged``/``restart_required``/``name``
(the canonical key written)/``plugin``; ``install`` → ``hermes_cli.plugins_cmd.dashboard_install_plugin``'s
ok payload; ``inspect`` → ``ok``/``agent``/``desktop``/``agent_name``/``desktop_name``/``sha`` (the commit
read)/``warnings``/``insecure`` or ``ok=false`` + ``error``; ``toggle``/``install``/``update`` that loaded a plugin also carry ``gateway_reloaded`` (the
running gateway picked it up and re-wired its handlers) and ``activation`` — the honest split of what is
live now vs deferred, so ``restart_required`` is True only when no gateway answered or the running
gateway/backend cannot import the plugin's Python dependencies (``activation.missing_dependencies``); ``update`` → ``ok``/``unchanged``/``sha``, or ``ok=false`` + ``consent_required`` with the
``delta`` (``{surface: [added...]}``) / ``delta_lines`` a widened pin adds — nothing changed until the
client retries with ``accept_capabilities`` — or ``ok=false`` + ``scan_blocked`` with ``scan_verdict`` /
``scan_findings`` (retry a caution verdict with ``force``); ``remove`` → ``ok``/``name`` plus
``cleared_memory_provider`` when the removed plugin was the live ``memory.provider``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PluginsManageResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub activation: ::std::option::Option<PluginActivation>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub after_install_path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub agent: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub agent_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub auto_apply: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub bundled_count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub check_hours: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cleared_memory_provider: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub consent_required: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub delta: ::std::option::Option<
        ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub delta_lines: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub desktop: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub desktop_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub gateway_reloaded: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub insecure: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub known_issues: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub missing_env: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ok: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub onboarding: ::std::option::Option<::std::vec::Vec<OnboardingCatalogPlugin>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub paired_with_agent: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plugin: ::std::option::Option<AgentPluginRow>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plugin_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plugins: ::std::option::Option<::std::vec::Vec<AgentPluginRow>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub presence: ::std::option::Option<::std::vec::Vec<CatalogPluginPresence>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub python_dependencies: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restart_required: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub results: ::std::option::Option<::std::vec::Vec<PluginUpdateAllRow>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scan_blocked: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scan_findings: ::std::option::Option<::std::vec::Vec<PluginScanFinding>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scan_verdict: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub sha: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skipped: ::std::option::Option<::std::vec::Vec<PluginUpdateAllSkip>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unchanged: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unpaired_from: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub user_count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub warnings: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub written: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///``tools/drive_preview_tool.py`` and ``tools/annotate_preview_tool.py`` field sets.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PreviewActRequestParams {
    pub action: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub allow_shortcut: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub amount: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub full: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub max: ::std::option::Option<i64>,
    #[serde(rename = "ref", skip_serializing_if = "::std::option::Option::is_none")]
    pub ref_: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub selector: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub submit: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub to: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub vault: ::std::option::Option<PreviewVaultOperation>,
}
///``tools/preview_tool.py``; ``url`` '' closes every tab.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PreviewClosePayload {
    #[serde(default)]
    pub url: ::std::string::String,
}
///``tools/open_preview_tool.py``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PreviewOpenPayload {
    #[serde(default)]
    pub label: ::std::string::String,
    pub url: ::std::string::String,
}
///`PreviewRestartParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PreviewRestartParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    pub url: ::std::string::String,
}
///``methods_prompt`` restart body + ``agent_callbacks._preview_restart_callbacks``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PreviewRestartProgressPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub level: ::std::option::Option<::std::string::String>,
    pub task_id: ::std::string::String,
    pub text: ::std::string::String,
}
///Internal vault transport, never arguments exposed to the model.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PreviewVaultOperation {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub expression: ::std::option::Option<::std::string::String>,
    pub operation: PreviewVaultOperationOperation,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target: ::std::option::Option<::std::string::String>,
}
///`PreviewVaultOperationOperation`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PreviewVaultOperationOperation {
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "evaluate")]
    Evaluate,
    #[serde(rename = "close")]
    Close,
}
impl ::std::fmt::Display for PreviewVaultOperationOperation {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Open => f.write_str("open"),
            Self::Evaluate => f.write_str("evaluate"),
            Self::Close => f.write_str("close"),
        }
    }
}
impl ::std::str::FromStr for PreviewVaultOperationOperation {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "open" => Ok(Self::Open),
            "evaluate" => Ok(Self::Evaluate),
            "close" => Ok(Self::Close),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PreviewVaultOperationOperation {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PreviewVaultOperationOperation {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``tools/process_registry.py::list_sessions`` row plus the gateway's ``output_tail``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessEntry {
    #[serde(default)]
    pub command: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub completion_reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub detached: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub exit_code: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub exited_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub notify_on_complete: ::std::option::Option<bool>,
    #[serde(default)]
    pub output_preview: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub output_tail: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub owner_task_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pid: ::std::option::Option<i64>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_scoped: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_epoch: ::std::option::Option<f64>,
    #[serde(default = "defaults::process_entry_status")]
    pub status: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub uptime_seconds: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub watch_hit: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub watch_patterns: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`ProcessKillParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessKillParams {
    pub process_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///``tools/process_registry.py::kill_process`` snapshot; ``error`` rides on the failure statuses.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessKillResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub completion_reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub exit_code: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub output: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    pub status: ProcessKillStatus,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub termination_source: ::std::option::Option<::std::string::String>,
}
///`ProcessKillStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ProcessKillStatus {
    #[serde(rename = "killed")]
    Killed,
    #[serde(rename = "already_exited")]
    AlreadyExited,
    #[serde(rename = "not_found")]
    NotFound,
    #[serde(rename = "error")]
    Error,
}
impl ::std::fmt::Display for ProcessKillStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Killed => f.write_str("killed"),
            Self::AlreadyExited => f.write_str("already_exited"),
            Self::NotFound => f.write_str("not_found"),
            Self::Error => f.write_str("error"),
        }
    }
}
impl ::std::str::FromStr for ProcessKillStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "killed" => Ok(Self::Killed),
            "already_exited" => Ok(Self::AlreadyExited),
            "not_found" => Ok(Self::NotFound),
            "error" => Ok(Self::Error),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProcessKillStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProcessKillStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ProcessListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessListParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`ProcessListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProcessListResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub processes: ::std::vec::Vec<ProcessEntry>,
}
///`ProcessStopParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProcessStopParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///`ProcessStopResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProcessStopResult {
    #[serde(default)]
    pub delegations: i64,
    pub killed: i64,
}
///The profile's "Bot Chat" registry row; ``resolved_id`` is the live compression tip.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfileCanonicalSession {
    pub id: ::std::string::String,
    #[serde(default = "defaults::profile_canonical_session_last_active")]
    pub last_active: ProfileCanonicalSessionLastActive,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub live_message_count: ::std::option::Option<i64>,
    #[serde(default)]
    pub message_count: i64,
    #[serde(default)]
    pub preview: ::std::string::String,
    pub resolved_id: ::std::string::String,
    #[serde(default)]
    pub root_title: ::std::string::String,
    #[serde(default = "defaults::profile_canonical_session_started_at")]
    pub started_at: ProfileCanonicalSessionStartedAt,
    #[serde(default)]
    pub title: ::std::string::String,
}
///`ProfileCanonicalSessionLastActive`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfileCanonicalSessionLastActive {
    Number(f64),
    Integer(i64),
}
impl ::std::fmt::Display for ProfileCanonicalSessionLastActive {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Number(x) => x.fmt(f),
            Self::Integer(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for ProfileCanonicalSessionLastActive {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Number(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Integer(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProfileCanonicalSessionLastActive {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ProfileCanonicalSessionLastActive {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ProfileCanonicalSessionLastActive {
    fn default() -> Self {
        ProfileCanonicalSessionLastActive::Number(0_f64)
    }
}
impl ::std::convert::From<f64> for ProfileCanonicalSessionLastActive {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
impl ::std::convert::From<i64> for ProfileCanonicalSessionLastActive {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///`ProfileCanonicalSessionStartedAt`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfileCanonicalSessionStartedAt {
    Number(f64),
    Integer(i64),
}
impl ::std::fmt::Display for ProfileCanonicalSessionStartedAt {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Number(x) => x.fmt(f),
            Self::Integer(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for ProfileCanonicalSessionStartedAt {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Number(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Integer(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProfileCanonicalSessionStartedAt {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ProfileCanonicalSessionStartedAt {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ProfileCanonicalSessionStartedAt {
    fn default() -> Self {
        ProfileCanonicalSessionStartedAt::Number(0_f64)
    }
}
impl ::std::convert::From<f64> for ProfileCanonicalSessionStartedAt {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
impl ::std::convert::From<i64> for ProfileCanonicalSessionStartedAt {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
/**What ``hermes profile create`` prints about a new profile, read on the machine (and in the
profile scope) that made it: built after a local create, or sent by the gateway that made it
(``profiles.create`` with ``report``). The contract uses this type itself; a stdlib dataclass, so a
local create never loads pydantic. A client treats a receipt missing a field, or with a wrong type,
as an unknown outcome.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfileCreateReceipt {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub alias_collision: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub alias_path: ::std::option::Option<::std::string::String>,
    pub channels_left_behind: ::std::vec::Vec<::std::string::String>,
    pub cloned_plugins: ::std::vec::Vec<::std::string::String>,
    pub display_path: ::std::string::String,
    pub launch_label: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub memory_provider: ::std::option::Option<::std::string::String>,
    pub mirrored: ::std::collections::HashMap<
        ::std::string::String,
        ProfileCreateReceiptMirroredValue,
    >,
    pub path: ::std::string::String,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub served_now: ::std::option::Option<bool>,
    pub shared_channels: ::std::vec::Vec<::std::string::String>,
    pub skills_opted_out: bool,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub skills_synced: ::std::option::Option<i64>,
    pub source_label: ::std::string::String,
    pub warnings: ::std::vec::Vec<::std::string::String>,
}
///`ProfileCreateReceiptMirroredValue`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfileCreateReceiptMirroredValue {
    Boolean(bool),
    String(ProfileCreateReceiptMirroredValueString),
}
impl ::std::fmt::Display for ProfileCreateReceiptMirroredValue {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Boolean(x) => x.fmt(f),
            Self::String(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for ProfileCreateReceiptMirroredValue {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Boolean(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::String(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProfileCreateReceiptMirroredValue {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ProfileCreateReceiptMirroredValue {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::From<bool> for ProfileCreateReceiptMirroredValue {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
impl ::std::convert::From<ProfileCreateReceiptMirroredValueString>
for ProfileCreateReceiptMirroredValue {
    fn from(value: ProfileCreateReceiptMirroredValueString) -> Self {
        Self::String(value)
    }
}
///`ProfileCreateReceiptMirroredValueString`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ProfileCreateReceiptMirroredValueString {
    #[serde(rename = "shared")]
    Shared,
}
impl ::std::fmt::Display for ProfileCreateReceiptMirroredValueString {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Shared => f.write_str("shared"),
        }
    }
}
impl ::std::str::FromStr for ProfileCreateReceiptMirroredValueString {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "shared" => Ok(Self::Shared),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProfileCreateReceiptMirroredValueString {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for ProfileCreateReceiptMirroredValueString {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**What was copied from the launch profile; ``auth`` is ``"shared"`` when the new profile has no
auth.json of its own and reads the default root's.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfileMirrored {
    #[serde(default = "defaults::profile_mirrored_auth")]
    pub auth: ProfileMirroredAuth,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub env: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub model_inherited: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub voice: bool,
}
impl ::std::default::Default for ProfileMirrored {
    fn default() -> Self {
        Self {
            auth: defaults::profile_mirrored_auth(),
            env: Default::default(),
            model_inherited: Default::default(),
            voice: Default::default(),
        }
    }
}
///`ProfileMirroredAuth`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfileMirroredAuth {
    Boolean(bool),
    String(ProfileMirroredAuthString),
}
impl ::std::fmt::Display for ProfileMirroredAuth {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Boolean(x) => x.fmt(f),
            Self::String(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for ProfileMirroredAuth {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Boolean(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::String(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProfileMirroredAuth {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProfileMirroredAuth {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ProfileMirroredAuth {
    fn default() -> Self {
        ProfileMirroredAuth::Boolean(false)
    }
}
impl ::std::convert::From<bool> for ProfileMirroredAuth {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
impl ::std::convert::From<ProfileMirroredAuthString> for ProfileMirroredAuth {
    fn from(value: ProfileMirroredAuthString) -> Self {
        Self::String(value)
    }
}
///`ProfileMirroredAuthString`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ProfileMirroredAuthString {
    #[serde(rename = "shared")]
    Shared,
}
impl ::std::fmt::Display for ProfileMirroredAuthString {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Shared => f.write_str("shared"),
        }
    }
}
impl ::std::str::FromStr for ProfileMirroredAuthString {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "shared" => Ok(Self::Shared),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProfileMirroredAuthString {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProfileMirroredAuthString {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ProfileModelPin`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProfileModelPin {
    #[serde(default)]
    pub default: ::std::string::String,
    #[serde(default)]
    pub provider: ::std::string::String,
}
///`ProfileNameParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProfileNameParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///Any method the desktop may route to a named profile (``requestGatewayForProfile`` adds ``profile``).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProfileParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///One roster row; the session fields are present only with ``include_sessions``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfileRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub canonical_session: ::std::option::Option<ProfileCanonicalSession>,
    #[serde(default)]
    pub description: ::std::string::String,
    #[serde(default)]
    pub display_name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub has_avatar: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub is_default: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_session: ::std::option::Option<ProfileSessionPreview>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    pub path: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub previous_names: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub skill_count: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ui_meta: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub ui_meta_revisions: ::std::collections::HashMap<::std::string::String, i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub worker_session: ::std::option::Option<ProfileWorkerSession>,
}
///Newest human-facing session of a profile (``_latest_profile_session_rows``).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfileSessionPreview {
    pub id: ::std::string::String,
    #[serde(default = "defaults::profile_session_preview_last_active")]
    pub last_active: ProfileSessionPreviewLastActive,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub live_message_count: ::std::option::Option<i64>,
    #[serde(default)]
    pub message_count: i64,
    #[serde(default)]
    pub preview: ::std::string::String,
    #[serde(default = "defaults::profile_session_preview_started_at")]
    pub started_at: ProfileSessionPreviewStartedAt,
    #[serde(default)]
    pub title: ::std::string::String,
}
///`ProfileSessionPreviewLastActive`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfileSessionPreviewLastActive {
    Number(f64),
    Integer(i64),
}
impl ::std::fmt::Display for ProfileSessionPreviewLastActive {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Number(x) => x.fmt(f),
            Self::Integer(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for ProfileSessionPreviewLastActive {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Number(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Integer(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProfileSessionPreviewLastActive {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProfileSessionPreviewLastActive {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ProfileSessionPreviewLastActive {
    fn default() -> Self {
        ProfileSessionPreviewLastActive::Number(0_f64)
    }
}
impl ::std::convert::From<f64> for ProfileSessionPreviewLastActive {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
impl ::std::convert::From<i64> for ProfileSessionPreviewLastActive {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///`ProfileSessionPreviewStartedAt`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfileSessionPreviewStartedAt {
    Number(f64),
    Integer(i64),
}
impl ::std::fmt::Display for ProfileSessionPreviewStartedAt {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Number(x) => x.fmt(f),
            Self::Integer(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for ProfileSessionPreviewStartedAt {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Number(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Integer(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProfileSessionPreviewStartedAt {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProfileSessionPreviewStartedAt {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ProfileSessionPreviewStartedAt {
    fn default() -> Self {
        ProfileSessionPreviewStartedAt::Number(0_f64)
    }
}
impl ::std::convert::From<f64> for ProfileSessionPreviewStartedAt {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
impl ::std::convert::From<i64> for ProfileSessionPreviewStartedAt {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///Newest kanban/tool worker row, so rosters can show a profile as working.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfileWorkerSession {
    pub id: ::std::string::String,
    #[serde(default = "defaults::profile_worker_session_last_active")]
    pub last_active: ProfileWorkerSessionLastActive,
    #[serde(default)]
    pub source: ::std::string::String,
    #[serde(default)]
    pub title: ::std::string::String,
}
///`ProfileWorkerSessionLastActive`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfileWorkerSessionLastActive {
    Number(f64),
    Integer(i64),
}
impl ::std::fmt::Display for ProfileWorkerSessionLastActive {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Number(x) => x.fmt(f),
            Self::Integer(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for ProfileWorkerSessionLastActive {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Number(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Integer(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProfileWorkerSessionLastActive {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProfileWorkerSessionLastActive {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ProfileWorkerSessionLastActive {
    fn default() -> Self {
        ProfileWorkerSessionLastActive::Number(0_f64)
    }
}
impl ::std::convert::From<f64> for ProfileWorkerSessionLastActive {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
impl ::std::convert::From<i64> for ProfileWorkerSessionLastActive {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///Per-section outcome; only the sections the request carried are present.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProfilesConfigureApplied {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mcp_servers: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skills: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub soul: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub toolsets: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ui_meta: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ui_meta_conflicts: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, UiMetaConflict>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ui_meta_revisions: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, i64>,
    >,
}
///Sections are independent; ``ui_meta_expected_revisions`` is a per-key compare-and-swap.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesConfigureParams {
    #[serde(default = "defaults::profiles_configure_params_confirm_expensive_model")]
    pub confirm_expensive_model: ProfilesConfigureParamsConfirmExpensiveModel,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub disabled_skills: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled_mcp_servers: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled_toolsets: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub soul: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ui_meta: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ui_meta_expected_revisions: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, i64>,
    >,
}
impl ::std::default::Default for ProfilesConfigureParams {
    fn default() -> Self {
        Self {
            confirm_expensive_model: defaults::profiles_configure_params_confirm_expensive_model(),
            description: Default::default(),
            disabled_skills: Default::default(),
            enabled_mcp_servers: Default::default(),
            enabled_toolsets: Default::default(),
            model: Default::default(),
            name: Default::default(),
            profile: Default::default(),
            provider: Default::default(),
            soul: Default::default(),
            ui_meta: Default::default(),
            ui_meta_expected_revisions: Default::default(),
        }
    }
}
///`ProfilesConfigureParamsConfirmExpensiveModel`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesConfigureParamsConfirmExpensiveModel {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesConfigureParamsConfirmExpensiveModel {
    fn default() -> Self {
        ProfilesConfigureParamsConfirmExpensiveModel::Null
    }
}
impl ::std::convert::From<bool> for ProfilesConfigureParamsConfirmExpensiveModel {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///``confirm_required`` mirrors ``config.set``: a guarded model pick wrote nothing yet.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesConfigureResult {
    pub applied: ProfilesConfigureApplied,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm_message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm_required: ::std::option::Option<bool>,
    pub ok: bool,
}
/**``clone_from`` omitted = fresh profile + bundled skills (with ``clone_all``: a full copy of the
active profile, no bundled skills); ``mirror_credentials`` and
``share_auth`` default on (the bot page's defaults) so a headless bot has a provider.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesCreateParams {
    #[serde(default = "defaults::profiles_create_params_clone_all")]
    pub clone_all: ProfilesCreateParamsCloneAll,
    #[serde(default = "defaults::profiles_create_params_clone_channels")]
    pub clone_channels: ProfilesCreateParamsCloneChannels,
    #[serde(default = "defaults::profiles_create_params_clone_config")]
    pub clone_config: ProfilesCreateParamsCloneConfig,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub clone_from: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::profiles_create_params_mirror_credentials")]
    pub mirror_credentials: ProfilesCreateParamsMirrorCredentials,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(default = "defaults::profiles_create_params_no_alias")]
    pub no_alias: ProfilesCreateParamsNoAlias,
    #[serde(default = "defaults::profiles_create_params_no_skills")]
    pub no_skills: ProfilesCreateParamsNoSkills,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::profiles_create_params_report")]
    pub report: ProfilesCreateParamsReport,
    #[serde(default = "defaults::profiles_create_params_share_auth")]
    pub share_auth: ProfilesCreateParamsShareAuth,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub soul: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::profiles_create_params_sync_imports")]
    pub sync_imports: ProfilesCreateParamsSyncImports,
}
///`ProfilesCreateParamsCloneAll`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesCreateParamsCloneAll {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesCreateParamsCloneAll {
    fn default() -> Self {
        ProfilesCreateParamsCloneAll::Null
    }
}
impl ::std::convert::From<bool> for ProfilesCreateParamsCloneAll {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesCreateParamsCloneChannels`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesCreateParamsCloneChannels {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesCreateParamsCloneChannels {
    fn default() -> Self {
        ProfilesCreateParamsCloneChannels::Null
    }
}
impl ::std::convert::From<bool> for ProfilesCreateParamsCloneChannels {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesCreateParamsCloneConfig`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesCreateParamsCloneConfig {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesCreateParamsCloneConfig {
    fn default() -> Self {
        ProfilesCreateParamsCloneConfig::Null
    }
}
impl ::std::convert::From<bool> for ProfilesCreateParamsCloneConfig {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesCreateParamsMirrorCredentials`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesCreateParamsMirrorCredentials {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesCreateParamsMirrorCredentials {
    fn default() -> Self {
        ProfilesCreateParamsMirrorCredentials::Null
    }
}
impl ::std::convert::From<bool> for ProfilesCreateParamsMirrorCredentials {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesCreateParamsNoAlias`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesCreateParamsNoAlias {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesCreateParamsNoAlias {
    fn default() -> Self {
        ProfilesCreateParamsNoAlias::Null
    }
}
impl ::std::convert::From<bool> for ProfilesCreateParamsNoAlias {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesCreateParamsNoSkills`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesCreateParamsNoSkills {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesCreateParamsNoSkills {
    fn default() -> Self {
        ProfilesCreateParamsNoSkills::Null
    }
}
impl ::std::convert::From<bool> for ProfilesCreateParamsNoSkills {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesCreateParamsReport`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesCreateParamsReport {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesCreateParamsReport {
    fn default() -> Self {
        ProfilesCreateParamsReport::Null
    }
}
impl ::std::convert::From<bool> for ProfilesCreateParamsReport {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesCreateParamsShareAuth`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesCreateParamsShareAuth {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesCreateParamsShareAuth {
    fn default() -> Self {
        ProfilesCreateParamsShareAuth::Null
    }
}
impl ::std::convert::From<bool> for ProfilesCreateParamsShareAuth {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesCreateParamsSyncImports`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesCreateParamsSyncImports {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesCreateParamsSyncImports {
    fn default() -> Self {
        ProfilesCreateParamsSyncImports::Null
    }
}
impl ::std::convert::From<bool> for ProfilesCreateParamsSyncImports {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesCreateResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesCreateResult {
    pub mirrored: ProfileMirrored,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub model_set: bool,
    pub name: ::std::string::String,
    #[serde(default = "defaults::default_bool::<true>")]
    pub ok: bool,
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub receipt: ::std::option::Option<ProfileCreateReceipt>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub soul_written: bool,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub warnings: ::std::vec::Vec<::std::string::String>,
}
///Editor snapshot; ``toolsets_pinned`` says whether ``tools.enabled_toolsets`` is explicit.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesDescribeResult {
    #[serde(default)]
    pub description: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub mcp_servers: ::std::vec::Vec<McpServerEntry>,
    pub model: ProfileModelPin,
    pub name: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub skills: ::std::vec::Vec<CapabilityEntry>,
    #[serde(default)]
    pub soul: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub toolsets: ::std::vec::Vec<ToolsetEntry>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub toolsets_pinned: bool,
}
///`ProfilesGetAssetParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProfilesGetAssetParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub asset: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///Absent is ``found: false``, not an error.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesGetAssetResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub data: ::std::option::Option<::std::string::String>,
    pub found: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mime: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub size: ::std::option::Option<i64>,
}
///`ProfilesListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesListParams {
    #[serde(default = "defaults::profiles_list_params_include_sessions")]
    pub include_sessions: ProfilesListParamsIncludeSessions,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for ProfilesListParams {
    fn default() -> Self {
        Self {
            include_sessions: defaults::profiles_list_params_include_sessions(),
            profile: Default::default(),
        }
    }
}
///`ProfilesListParamsIncludeSessions`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesListParamsIncludeSessions {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesListParamsIncludeSessions {
    fn default() -> Self {
        ProfilesListParamsIncludeSessions::Null
    }
}
impl ::std::convert::From<bool> for ProfilesListParamsIncludeSessions {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
/**``bot_mode_protocol`` tells clients this backend injects the teammate protocol itself;
``install_id`` (as on ``/api/status``) names the machine that answered.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesListResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub bot_mode_protocol: bool,
    #[serde(default)]
    pub install_id: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub profiles: ::std::vec::Vec<ProfileRow>,
}
impl ::std::default::Default for ProfilesListResult {
    fn default() -> Self {
        Self {
            bot_mode_protocol: defaults::default_bool::<true>(),
            install_id: Default::default(),
            profiles: Default::default(),
        }
    }
}
///``data`` is a data URL or bare base64 (PNG/JPEG/WebP, sniffed); ``clear`` deletes instead.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesSetAssetParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub asset: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::profiles_set_asset_params_clear")]
    pub clear: ProfilesSetAssetParamsClear,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub data: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for ProfilesSetAssetParams {
    fn default() -> Self {
        Self {
            asset: Default::default(),
            clear: defaults::profiles_set_asset_params_clear(),
            data: Default::default(),
            name: Default::default(),
            profile: Default::default(),
        }
    }
}
///`ProfilesSetAssetParamsClear`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProfilesSetAssetParamsClear {
    Boolean(bool),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for ProfilesSetAssetParamsClear {
    fn default() -> Self {
        ProfilesSetAssetParamsClear::Null
    }
}
impl ::std::convert::From<bool> for ProfilesSetAssetParamsClear {
    fn from(value: bool) -> Self {
        Self::Boolean(value)
    }
}
///`ProfilesSetAssetResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProfilesSetAssetResult {
    pub asset: ::std::string::String,
    #[serde(default = "defaults::default_bool::<true>")]
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub removed: ::std::option::Option<i64>,
    #[serde(default)]
    pub size: i64,
}
///``agent/coding_context.py::project_facts_for`` — the system prompt's coding-context detection.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectFacts {
    #[serde(rename = "contextFiles")]
    pub context_files: ::std::vec::Vec<::std::string::String>,
    pub manifests: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "packageManagers")]
    pub package_managers: ::std::vec::Vec<::std::string::String>,
    pub root: ::std::string::String,
    #[serde(rename = "verifyCommands")]
    pub verify_commands: ::std::vec::Vec<::std::string::String>,
}
///`ProjectFactsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProjectFactsParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///``facts`` null outside a workspace (or when detection failed).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProjectFactsResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub facts: ::std::option::Option<ProjectFacts>,
}
///``hermes_cli/projects_db.py::ProjectFolder.to_dict``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectFolder {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub added_at: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub is_primary: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
    pub path: ::std::string::String,
}
///`ProjectFolderParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectFolderParams {
    pub id: ::std::string::String,
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///Any method addressed at one stored project (``5062`` when the id resolves to nothing).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectIdParams {
    pub id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///``hermes_cli/projects_db.py::Project.to_dict`` — one stored project with its folders.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectInfo {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub archived: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub board_slug: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    pub created_at: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub folders: ::std::vec::Vec<ProjectFolder>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub icon: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub primary_path: ::std::option::Option<::std::string::String>,
    pub slug: ::std::string::String,
}
///``tui_gateway/server.py::_project_info_for_cwd``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectRef {
    pub id: ::std::string::String,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub primary_path: ::std::option::Option<::std::string::String>,
    pub slug: ::std::string::String,
}
///`ProjectResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectResult {
    pub project: ProjectInfo,
}
///One branch / worktree / kanban lane inside a repo; ``sessions`` is empty unless hydrated.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectTreeLane {
    pub id: ::std::string::String,
    #[serde(rename = "isGit", default = "defaults::default_bool::<true>")]
    pub is_git: bool,
    #[serde(rename = "isKanban", default)]
    pub is_kanban: bool,
    #[serde(rename = "isMain", default)]
    pub is_main: bool,
    pub label: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub sessions: ::std::vec::Vec<ProjectTreeSession>,
}
///``project_tree._project_node`` — explicit, auto (git root) or the synthetic Home bucket.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectTreeNode {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub icon: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    #[serde(rename = "isAuto", default)]
    pub is_auto: bool,
    #[serde(rename = "isNoProject", default)]
    pub is_no_project: bool,
    pub label: ::std::string::String,
    #[serde(rename = "lastActive", default)]
    pub last_active: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "previewSessions",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub preview_sessions: ::std::vec::Vec<ProjectTreeSession>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub repos: ::std::vec::Vec<ProjectTreeRepo>,
    #[serde(rename = "sessionCount", default)]
    pub session_count: i64,
    #[serde(
        rename = "sessionIds",
        default,
        skip_serializing_if = "::std::vec::Vec::is_empty"
    )]
    pub session_ids: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "totalCostUsd", default)]
    pub total_cost_usd: f64,
    #[serde(rename = "totalTokens", default)]
    pub total_tokens: i64,
}
///`ProjectTreeRepo`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectTreeRepo {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub groups: ::std::vec::Vec<ProjectTreeLane>,
    pub id: ::std::string::String,
    pub label: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub path: ::std::option::Option<::std::string::String>,
    #[serde(rename = "sessionCount", default)]
    pub session_count: i64,
}
/**``methods_projects._project_tree_row`` + ``project_tree.stamp_profile``: the minimal row the
sidebar renders, stamped with the profile it belongs to.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectTreeSession {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actual_cost_usd: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub archived: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub continuation_kind: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ended_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub estimated_cost_usd: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub git_branch: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub git_repo_root: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub handoff_platform: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub handoff_state: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    #[serde(default)]
    pub input_tokens: i64,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub is_active: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_active: ::std::option::Option<f64>,
    #[serde(
        rename = "_lineage_ids",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub lineage_ids: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(
        rename = "_lineage_root_id",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub lineage_root_id: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub message_count: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub output_tokens: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub parent_session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pinned: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub preview: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub tool_call_count: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unread: ::std::option::Option<bool>,
}
///`ProjectsAddFolderParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsAddFolderParams {
    pub id: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub is_primary: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ProjectsArchiveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsArchiveParams {
    pub id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub restore: bool,
}
///``use`` also activates the new project.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsCreateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub board_slug: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub folders: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub icon: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub primary_path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub slug: ::std::option::Option<::std::string::String>,
    #[serde(rename = "use", default)]
    pub use_: bool,
}
///``scan`` asks the host to walk the policy roots itself (remote-gateway desktop).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProjectsDiscoverReposParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub scan: bool,
}
///`ProjectsDiscoverReposResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsDiscoverReposResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub discovery_policy: ::std::option::Option<RepoDiscoveryPolicy>,
    pub repos: ::std::vec::Vec<DiscoveredRepo>,
}
///Absent ``cwd`` resolves the gateway's default completion cwd.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProjectsForCwdParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ProjectsForCwdResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsForCwdResult {
    #[serde(default)]
    pub branch: ::std::string::String,
    pub cwd: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub project: ::std::option::Option<ProjectInfo>,
}
///``methods_projects._projects_payload``: every project (archived included) + the active id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub active_id: ::std::option::Option<::std::string::String>,
    pub projects: ::std::vec::Vec<ProjectInfo>,
}
///`ProjectsProjectSessionsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsProjectSessionsParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub project_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_limit: ::std::option::Option<i64>,
}
///`ProjectsProjectSessionsResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProjectsProjectSessionsResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub project: ::std::option::Option<ProjectTreeNode>,
}
///Repos as ``{root, label}`` objects or bare root strings; entries without a root are skipped.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProjectsRecordReposParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub discovery_policy: ::std::option::Option<RepoDiscoveryPolicyParams>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub repos: ::std::option::Option<
        ::std::vec::Vec<ProjectsRecordReposParamsReposItem>,
    >,
}
///`ProjectsRecordReposParamsReposItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum ProjectsRecordReposParamsReposItem {
    RecordRepoItem(RecordRepoItem),
    String(::std::string::String),
}
impl ::std::convert::From<RecordRepoItem> for ProjectsRecordReposParamsReposItem {
    fn from(value: RecordRepoItem) -> Self {
        Self::RecordRepoItem(value)
    }
}
///`ProjectsRecordReposResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsRecordReposResult {
    pub accepted: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub discovery_policy: ::std::option::Option<RepoDiscoveryPolicy>,
    pub repos: ::std::vec::Vec<DiscoveredRepo>,
}
///No ``id`` (or null) clears the active project.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProjectsSetActiveParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ProjectsTreeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProjectsTreeParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub preview_limit: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_limit: ::std::option::Option<i64>,
}
///`ProjectsTreeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsTreeResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub active_id: ::std::option::Option<::std::string::String>,
    pub projects: ::std::vec::Vec<ProjectTreeNode>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub scoped_session_ids: ::std::vec::Vec<::std::string::String>,
}
///Absent keys are left untouched; ``''`` clears ``color`` / ``icon``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProjectsUpdateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub board_slug: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub color: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub icon: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
/**``agent.prompt_cache_clock.cache_window``: until when the session's cached prompt prefix is warm.
``guaranteed_until``: the whole prefix is warm before it (a documented minimum or a proven tier);
``estimated_until``: certainly gone after it; between the two it may still be warm. ``coverage``
maps each cached tier to its deadline. ``confidence`` is ``proven`` | ``declared`` | ``assumed`` |
``unknown``; times are epoch seconds.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PromptCacheWindow {
    pub confidence: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub coverage: ::std::collections::HashMap<::std::string::String, f64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub estimated_until: ::std::option::Option<f64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub guaranteed_until: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub learned: ::std::option::Option<::std::string::String>,
    pub reason: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub refreshed_at: ::std::option::Option<f64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub tier: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub tier_pending: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub warming_off: bool,
}
///`PromptCancelParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PromptCancelParams {
    pub admission_id: ::std::string::String,
    pub session_id: ::std::string::String,
}
///`PromptReceiptParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PromptReceiptParams {
    pub admission_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub include_result: ::std::option::Option<bool>,
    pub session_id: ::std::string::String,
}
/**``result`` / ``usage``: the structured turn result committed at settlement, only with
``include_result`` on a terminal admission that saved one.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PromptReceiptResult {
    pub admission_id: ::std::string::String,
    pub authority_epoch: i64,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub execution_generation: ::std::option::Option<i64>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub outcome: ::std::option::Option<::std::string::String>,
    #[serde(rename = "ref")]
    pub ref_: CanonicalSessionRef,
    #[serde(default = "defaults::prompt_receipt_result_result")]
    pub result: ::serde_json::Value,
    pub sequence: i64,
    pub status: PromptReceiptResultStatus,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
}
///`PromptReceiptResultStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PromptReceiptResultStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "started")]
    Started,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "terminal")]
    Terminal,
}
impl ::std::fmt::Display for PromptReceiptResultStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Started => f.write_str("started"),
            Self::Unknown => f.write_str("unknown"),
            Self::Terminal => f.write_str("terminal"),
        }
    }
}
impl ::std::str::FromStr for PromptReceiptResultStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "started" => Ok(Self::Started),
            "unknown" => Ok(Self::Unknown),
            "terminal" => Ok(Self::Terminal),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PromptReceiptResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PromptReceiptResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`PromptResolveUnknownParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PromptResolveUnknownParams {
    pub admission_id: ::std::string::String,
    pub execution_generation: i64,
    pub session_id: ::std::string::String,
}
///`PromptResponseResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PromptResponseResult {
    pub prompt_id: ::std::string::String,
    pub status: PromptResponseResultStatus,
}
///`PromptResponseResultStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PromptResponseResultStatus {
    #[serde(rename = "resolved")]
    Resolved,
    #[serde(rename = "already_resolved")]
    AlreadyResolved,
}
impl ::std::fmt::Display for PromptResponseResultStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Resolved => f.write_str("resolved"),
            Self::AlreadyResolved => f.write_str("already_resolved"),
        }
    }
}
impl ::std::str::FromStr for PromptResponseResultStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "resolved" => Ok(Self::Resolved),
            "already_resolved" => Ok(Self::AlreadyResolved),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PromptResponseResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PromptResponseResultStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``text`` is normally a string; the relay / hosted paths may hand a structured (parts list)
payload, and the busy path renders it. Truncation (rewind / edit / regenerate) needs explicit
consent: ``confirm_truncate`` plus one durable target (``truncate_before_row_id`` preferred,
``truncate_before_message_id``, or the legacy ``truncate_before_user_ordinal``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct PromptSubmitParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm_deep_truncate: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm_empty_truncate: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub confirm_truncate: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_kind: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub interrupted: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub queued: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rebind_survivor_row_ids: ::std::option::Option<::std::vec::Vec<i64>>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub surface: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::prompt_submit_params_text")]
    pub text: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title_preview: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub truncate_before_message_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub truncate_before_row_id: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub truncate_before_user_ordinal: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub voice_context: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub voice_turn: ::std::option::Option<bool>,
}
/**``status`` is absent only on the typed-stop-phrase reply (``voice_stopped``). After a
truncation the survivor row ids let the client rebind its cached ``rowId``s (``None`` map
entries: drop the cached id). ``turn_isolation`` marks a compute-host dispatch.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct PromptSubmitResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub admission_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub forwarded: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<PromptSubmitStatus>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub survivor_row_id_map: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ::std::option::Option<i64>>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub survivor_user_row_ids: ::std::option::Option<
        ::std::vec::Vec<::std::option::Option<i64>>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_isolation: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub user_row_id: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub voice_stopped: ::std::option::Option<bool>,
}
///`PromptSubmitStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum PromptSubmitStatus {
    #[serde(rename = "streaming")]
    Streaming,
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "steered")]
    Steered,
    #[serde(rename = "redirected")]
    Redirected,
}
impl ::std::fmt::Display for PromptSubmitStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Streaming => f.write_str("streaming"),
            Self::Queued => f.write_str("queued"),
            Self::Steered => f.write_str("steered"),
            Self::Redirected => f.write_str("redirected"),
        }
    }
}
impl ::std::str::FromStr for PromptSubmitStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "streaming" => Ok(Self::Streaming),
            "queued" => Ok(Self::Queued),
            "steered" => Ok(Self::Steered),
            "redirected" => Ok(Self::Redirected),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for PromptSubmitStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for PromptSubmitStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``hermes_cli/inventory.py::_apply_limits`` — ``account``: the whole login is rate-limited until
``resets_at`` (ISO, absent when unknown); ``models``: only these models are, each until its time.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProviderLimit {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub models: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resets_at: ::std::option::Option<::std::string::String>,
    pub scope: ProviderLimitScope,
}
///`ProviderLimitScope`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ProviderLimitScope {
    #[serde(rename = "account")]
    Account,
    #[serde(rename = "models")]
    Models,
}
impl ::std::fmt::Display for ProviderLimitScope {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Account => f.write_str("account"),
            Self::Models => f.write_str("models"),
        }
    }
}
impl ::std::str::FromStr for ProviderLimitScope {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "account" => Ok(Self::Account),
            "models" => Ok(Self::Models),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProviderLimitScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProviderLimitScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``hermes_cli/inventory.py::_apply_usage`` — the provider's subscription usage, from cache.

Multi-entry credential pools carry ``accounts`` (one row per account; the legacy ``windows``
stays EMPTY there — a provider-wide percentage across different logins would be fabricated).
Single-account providers keep the legacy ``windows`` gauge.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ProviderUsage {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub accounts: ::std::option::Option<::std::vec::Vec<ProviderUsageAccount>>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub windows: ::std::vec::Vec<ProviderUsageWindow>,
}
/**One account of a provider's credential pool (``hermes_cli/inventory.py::_pool_usage_accounts``).
``id`` is a stable non-secret account identity (never a key or URL); ``label`` may be empty (UI
falls back to a localized "Account N"). ``windows`` is empty while the account's usage is not
yet known — state carries the meaning, never a fabricated gauge.

``state``: ``ready`` — live quota below the cap (numeric windows present); ``limited`` — a live
credential-wide cooldown or exhausted account-scoped quota windows; ``unknown`` — no live
numeric windows (failed/empty fetch, stale snapshot, provider without a usage API);
``unavailable`` — DEAD auth row (kept visible, never a quota row).

``resets_at``: for a limited account, the LATEST of its exhausted account-scoped windows (or a
live cooldown when later); ``None`` when unknown (the frontend renders its own advisory, e.g.
the earliest limited sibling).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProviderUsageAccount {
    pub id: ::std::string::String,
    #[serde(default)]
    pub label: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resets_at: ::std::option::Option<::std::string::String>,
    pub state: ProviderUsageAccountState,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub windows: ::std::vec::Vec<ProviderUsageWindow>,
}
///`ProviderUsageAccountState`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ProviderUsageAccountState {
    #[serde(rename = "ready")]
    Ready,
    #[serde(rename = "limited")]
    Limited,
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "unavailable")]
    Unavailable,
}
impl ::std::fmt::Display for ProviderUsageAccountState {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Ready => f.write_str("ready"),
            Self::Limited => f.write_str("limited"),
            Self::Unknown => f.write_str("unknown"),
            Self::Unavailable => f.write_str("unavailable"),
        }
    }
}
impl ::std::str::FromStr for ProviderUsageAccountState {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "ready" => Ok(Self::Ready),
            "limited" => Ok(Self::Limited),
            "unknown" => Ok(Self::Unknown),
            "unavailable" => Ok(Self::Unavailable),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProviderUsageAccountState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProviderUsageAccountState {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**One subscription usage window (``agent/account_usage.py::AccountUsageWindow``): e.g. the 5-hour
session or the weekly cap, with how much of it is spent and when it rolls over (ISO).

``scope``: ``account`` — exhausting the window exhausts the whole login (Codex session/weekly,
so a limited account's resets_at must wait for it); ``model`` — the window caps only one model
family (Anthropic Opus/Sonnet weekly) and can never imply the account itself is out of quota.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProviderUsageWindow {
    pub label: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resets_at: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::provider_usage_window_scope")]
    pub scope: ProviderUsageWindowScope,
    pub used_percent: f64,
}
///`ProviderUsageWindowScope`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ProviderUsageWindowScope {
    #[serde(rename = "account")]
    Account,
    #[serde(rename = "model")]
    Model,
}
impl ::std::fmt::Display for ProviderUsageWindowScope {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Account => f.write_str("account"),
            Self::Model => f.write_str("model"),
        }
    }
}
impl ::std::str::FromStr for ProviderUsageWindowScope {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "account" => Ok(Self::Account),
            "model" => Ok(Self::Model),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ProviderUsageWindowScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ProviderUsageWindowScope {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for ProviderUsageWindowScope {
    fn default() -> Self {
        ProviderUsageWindowScope::Account
    }
}
///`QueuedPrompt`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct QueuedPrompt {
    pub user: ::std::string::String,
}
///`ReactionAuthor`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ReactionAuthor {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "agent")]
    Agent,
}
impl ::std::fmt::Display for ReactionAuthor {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::User => f.write_str("user"),
            Self::Agent => f.write_str("agent"),
        }
    }
}
impl ::std::str::FromStr for ReactionAuthor {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "user" => Ok(Self::User),
            "agent" => Ok(Self::Agent),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ReactionAuthor {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ReactionAuthor {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``agent_callbacks`` reaction_callback.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReactionPayload {
    pub kind: ::std::string::String,
}
///`ReadRangeRequestParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReadRangeRequestParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub start: ::std::option::Option<i64>,
}
///`RecordRepoItem`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RecordRepoItem {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
    pub root: ::std::string::String,
}
/**A roster row the Desktop pushes (``tools/bot_relay.py::_normalize_roster_row``); invalid
rows are dropped server-side, so the shape stays open.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct RelayAgentRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub connection_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub connection_label: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub handle: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub online: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///``tools/bot_relay.py::enqueue_envelope``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RelayEnvelope {
    pub created_at: RelayEnvelopeCreatedAt,
    pub from_handle: ::std::string::String,
    pub from_profile: ::std::string::String,
    pub id: ::std::string::String,
    pub message: ::std::string::String,
    pub target_connection: ::std::string::String,
    pub target_handle: ::std::string::String,
    pub target_profile: ::std::string::String,
}
///`RelayEnvelopeCreatedAt`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum RelayEnvelopeCreatedAt {
    Integer(i64),
    Number(f64),
}
impl ::std::fmt::Display for RelayEnvelopeCreatedAt {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::Integer(x) => x.fmt(f),
            Self::Number(x) => x.fmt(f),
        }
    }
}
impl ::std::str::FromStr for RelayEnvelopeCreatedAt {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if let Ok(v) = value.parse() {
            Ok(Self::Integer(v))
        } else if let Ok(v) = value.parse() {
            Ok(Self::Number(v))
        } else {
            Err("string conversion failed for all variants".into())
        }
    }
}
impl ::std::convert::TryFrom<&str> for RelayEnvelopeCreatedAt {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for RelayEnvelopeCreatedAt {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::From<i64> for RelayEnvelopeCreatedAt {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for RelayEnvelopeCreatedAt {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///The shared owner serves ``/reload`` for one session the caller controls (``session_id``).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ReloadEnvParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///`ReloadEnvResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReloadEnvResult {
    pub updated: i64,
}
/**Without ``confirm`` the handler may answer ``confirm_required`` (per ``approvals.mcp_reload_confirm``);
``always`` persists the opt-out; ``rev`` is the config revision the caller wants loaded (coalescing).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ReloadMcpParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub always: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub confirm: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rev: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
/**``session``: what the calling local session's MCP servers did (a new policy generation, nothing to
change, or deferred while a turn runs or waits); ``unavailable``: configured servers that did not connect
beside what did apply; ``session_servers``: the MCP servers that session's committed policy runs.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReloadMcpResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub coalesced: ::std::option::Option<bool>,
    #[serde(default = "defaults::reload_mcp_result_host_ack")]
    pub host_ack: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub loaded_rev: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<ReloadMcpSession>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_servers: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    pub status: ReloadMcpStatus,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_isolation: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unavailable: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`ReloadMcpSession`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ReloadMcpSession {
    #[serde(rename = "applied")]
    Applied,
    #[serde(rename = "unchanged")]
    Unchanged,
    #[serde(rename = "busy")]
    Busy,
}
impl ::std::fmt::Display for ReloadMcpSession {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Applied => f.write_str("applied"),
            Self::Unchanged => f.write_str("unchanged"),
            Self::Busy => f.write_str("busy"),
        }
    }
}
impl ::std::str::FromStr for ReloadMcpSession {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "applied" => Ok(Self::Applied),
            "unchanged" => Ok(Self::Unchanged),
            "busy" => Ok(Self::Busy),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ReloadMcpSession {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ReloadMcpSession {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ReloadMcpStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ReloadMcpStatus {
    #[serde(rename = "confirm_required")]
    ConfirmRequired,
    #[serde(rename = "reloaded")]
    Reloaded,
}
impl ::std::fmt::Display for ReloadMcpStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::ConfirmRequired => f.write_str("confirm_required"),
            Self::Reloaded => f.write_str("reloaded"),
        }
    }
}
impl ::std::str::FromStr for ReloadMcpStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "confirm_required" => Ok(Self::ConfirmRequired),
            "reloaded" => Ok(Self::Reloaded),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ReloadMcpStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ReloadMcpStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``methods_projects._repo_discovery_policy`` — the effective ``desktop.repo_scan_*`` config.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RepoDiscoveryPolicy {
    pub enabled: bool,
    pub exclude_paths: ::std::vec::Vec<::std::string::String>,
    pub roots: ::std::vec::Vec<::std::string::String>,
}
///The policy the desktop scanned under (short or ``repo_scan_*`` long keys both accepted).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct RepoDiscoveryPolicyParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub exclude_paths: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub repo_scan_enabled: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub repo_scan_exclude_paths: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub repo_scan_roots: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub roots: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`RequestAnswerParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RequestAnswerParams {
    pub id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub result: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
}
///`RequestAnswerResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RequestAnswerResult {
    pub status: ClarifyLockStatus,
}
///`RequestCancelPayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RequestCancelPayload {
    pub id: ::std::string::String,
    pub method: ::std::string::String,
    pub reason: ::std::string::String,
}
///`ResumePhaseStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ResumePhaseStatus {
    #[serde(rename = "loading")]
    Loading,
    #[serde(rename = "complete")]
    Complete,
    #[serde(rename = "failed")]
    Failed,
}
impl ::std::fmt::Display for ResumePhaseStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Loading => f.write_str("loading"),
            Self::Complete => f.write_str("complete"),
            Self::Failed => f.write_str("failed"),
        }
    }
}
impl ::std::str::FromStr for ResumePhaseStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "loading" => Ok(Self::Loading),
            "complete" => Ok(Self::Complete),
            "failed" => Ok(Self::Failed),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ResumePhaseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ResumePhaseStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``server`` background_review_callback.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReviewSummaryPayload {
    pub text: ::std::string::String,
}
///`RollbackCheckpoint`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct RollbackCheckpoint {
    #[serde(default)]
    pub hash: ::std::string::String,
    #[serde(default)]
    pub message: ::std::string::String,
    #[serde(default)]
    pub timestamp: ::std::string::String,
}
///`RollbackDiffParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RollbackDiffParams {
    pub hash: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`RollbackDiffResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct RollbackDiffResult {
    #[serde(default)]
    pub diff: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rendered: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub stat: ::std::string::String,
}
///`RollbackListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RollbackListParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub undo_message_id: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub undo_since: ::std::option::Option<f64>,
}
///`RollbackListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RollbackListResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub checkpoints: ::std::vec::Vec<RollbackCheckpoint>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub undo_hint: ::std::option::Option<UndoRollbackHint>,
}
///`RollbackRestoreParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RollbackRestoreParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub all: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub file_path: ::std::option::Option<::std::string::String>,
    pub hash: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
/**``agent/checkpoints/manager.py::restore`` outcome; ``history_removed`` is added for a full
(non-file) restore that also rewound the live transcript.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RollbackRestoreResult {
    #[serde(default = "defaults::rollback_restore_result_debug")]
    pub debug: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub directory: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub failed_deletes: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub file: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub history_removed: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restored_files: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub restored_to: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skipped_oversize: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skipped_user_edits: ::std::option::Option<
        ::std::vec::Vec<::std::string::String>,
    >,
    pub success: bool,
}
///`RollbackSessionDiffParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RollbackSessionDiffParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
/**``gateway/session_tui_ops.py::_session_diff``: ``CheckpointManager.session_diff`` under the
session's frozen checkpoint policy (``enabled: false`` when that policy does not checkpoint).
``diff`` is bounded to fit one frame; ``diff_lines`` counts the whole body.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RollbackSessionDiffResult {
    #[serde(default)]
    pub diff: ::std::string::String,
    #[serde(default)]
    pub diff_lines: i64,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub empty: bool,
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub stat: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub success: bool,
}
/**``gateway/hosted_rooms.py::_room_from_row`` plus the branch-only keys ``create`` (legacy
adoption), ``state`` (``authority_claim``) and ``rename`` (``event``) add.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Room {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub adopted: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub authority_claim: ::std::option::Option<RoomEvent>,
    pub authority_epoch: i64,
    pub authority_gateway_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub claim_event: ::std::option::Option<RoomEvent>,
    pub created_at: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub disbanded_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub event: ::std::option::Option<RoomEvent>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub idempotent: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub latest_seq: ::std::option::Option<i64>,
    pub members: ::std::vec::Vec<RoomMember>,
    pub name: ::std::string::String,
    pub revision: i64,
    pub room_id: ::std::string::String,
    pub updated_at: f64,
}
/**``hosted_rooms._ACTOR_FIELDS``; member replies carry ``profile`` plus, when known,
``display_name`` and the peer ``connection_id`` (``hosted_room_discussion._member_actor``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomActor {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub connection_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_name: ::std::option::Option<::std::string::String>,
    pub id: ::std::string::String,
    pub kind: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`RoomAttachment`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomAttachment {
    pub attachment_id: ::std::string::String,
    pub created_at: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub event_id: ::std::option::Option<::std::string::String>,
    pub idempotent: bool,
    pub kind: ::std::string::String,
    pub mime: ::std::string::String,
    pub name: ::std::string::String,
    pub sha256: ::std::string::String,
    pub size: i64,
    pub state: ::std::string::String,
}
///`RoomAttachmentBytes`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomAttachmentBytes {
    pub attachment_id: ::std::string::String,
    pub created_at: f64,
    pub data_base64: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub event_id: ::std::option::Option<::std::string::String>,
    pub idempotent: bool,
    pub kind: ::std::string::String,
    pub mime: ::std::string::String,
    pub name: ::std::string::String,
    pub sha256: ::std::string::String,
    pub size: i64,
    pub state: ::std::string::String,
}
///`RoomAuthority`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomAuthority {
    pub epoch: i64,
    pub gateway_id: ::std::string::String,
}
/**``gateway/hosted_room_context.py::room_context``: the purpose and shared notes every member's turn
prompt carries (inside the user-role message).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomContext {
    #[serde(default)]
    pub lead_member_id: ::std::string::String,
    pub notes: ::std::string::String,
    pub purpose: ::std::string::String,
    #[serde(default = "defaults::room_context_routing")]
    pub routing: RoomContextRouting,
}
///`RoomContextRouting`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum RoomContextRouting {
    #[serde(rename = "everyone")]
    Everyone,
    #[serde(rename = "lead")]
    Lead,
    #[serde(rename = "auto")]
    Auto,
}
impl ::std::fmt::Display for RoomContextRouting {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Everyone => f.write_str("everyone"),
            Self::Lead => f.write_str("lead"),
            Self::Auto => f.write_str("auto"),
        }
    }
}
impl ::std::str::FromStr for RoomContextRouting {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "everyone" => Ok(Self::Everyone),
            "lead" => Ok(Self::Lead),
            "auto" => Ok(Self::Auto),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for RoomContextRouting {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for RoomContextRouting {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for RoomContextRouting {
    fn default() -> Self {
        RoomContextRouting::Everyone
    }
}
/**``HostedRoomService.status(room_id)``; ``pending_actions`` rows are the exact attempt
(``hosted_room_service.attempt_action``: ``kind`` + ``member_id``/``task_id``/``execution_generation``)
or the driver's approval action (``kind: approval`` + run/session/approval context), or a stalled
room preparation's Retry (``task_id`` ``prepare:<room_id>``, ``member_id`` the members not woken).
``member_activity`` lists live tasks in admission order (absent from older gateways).
``last_error`` is this room's last preparation failure, null once one succeeds.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomDriverStatus {
    pub blocked: bool,
    pub counts: ::std::collections::HashMap<::std::string::String, i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub max_continues: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub max_rounds: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub member_activity: ::std::vec::Vec<RoomMemberActivity>,
    pub peer_routes: ::std::vec::Vec<PeerRouteStatus>,
    pub pending_actions: ::std::vec::Vec<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub routing_modes: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    pub running: bool,
    pub working: bool,
}
///``gateway/hosted_rooms.py::_event_from_row``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomEvent {
    pub actor: RoomActor,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub authority_epoch: ::std::option::Option<i64>,
    pub created_at: f64,
    pub event_id: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub idempotent: bool,
    pub kind: ::std::string::String,
    pub payload: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    pub room_id: ::std::string::String,
    pub seq: i64,
}
///``gateway/hosted_room_execution_policy.py::execution_policy_mapping``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomExecutionPolicy {
    pub approval_mode: ::std::string::String,
    pub enabled_toolsets: ::std::vec::Vec<::std::string::String>,
    pub max_iterations: i64,
    pub policy_digest: ::std::string::String,
    pub target_profile: ::std::string::String,
    pub version: i64,
}
///``gateway/hosted_room_peer.py::GatewayRoomCatalog.as_mapping``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomLinkCatalog {
    pub attachments: bool,
    pub catalog_digest: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub endpoint: ::std::option::Option<RoomLinkEndpoint>,
    pub execution_policy: RoomExecutionPolicy,
    pub installation_id: ::std::string::String,
    pub link_modes: ::std::vec::Vec<::std::string::String>,
    pub persistent_process: bool,
    pub protocol_versions: ::std::vec::Vec<i64>,
    pub text: bool,
}
/**``GatewayRoomCatalog.endpoint_mapping``: ``url``/``transport_security`` when available,
``reason`` when not.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomLinkEndpoint {
    pub available: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub transport_security: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
}
///``enabled`` with ``profile``/``catalog``/``endpoint``, or disabled with a ``reason``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomLinkStatus {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub catalog: ::std::option::Option<RoomLinkCatalog>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub endpoint: ::std::option::Option<RoomLinkEndpoint>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
}
/**One roster row (``hosted_room_discussion.validate_roster``); legacy rooms may carry
pre-normalisation rows, so the set stays open.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct RoomMember {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub handle: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub member_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
}
/**One live room task: ``status`` is ``queued``, ``running`` or ``stopping``. ``thread_id`` and
``round_index`` name the thread and 0-based round it works in; ``started_at`` is when it began running;
``tool`` (the tool it is in now) and ``progress_at`` (its last frame) come only from the process running
the turn.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomMemberActivity {
    pub member_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub progress_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub round_index: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    pub status: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub thread_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool: ::std::option::Option<::std::string::String>,
}
///A roster row as the client proposes it; ``validate_roster`` owns the exact rules.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct RoomMemberInput {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub handle: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub member_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
}
///`RoomTaskReceipt`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomTaskReceipt {
    pub cancel_generation: i64,
    pub execution_generation: i64,
    pub room_id: ::std::string::String,
    pub status: ::std::string::String,
    pub task_id: ::std::string::String,
    pub thread_id: ::std::string::String,
    pub turn_id: ::std::string::String,
}
///`RoomTombstone`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RoomTombstone {
    pub disbanded_at: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub event: ::std::option::Option<RoomEvent>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub history_expired: ::std::option::Option<bool>,
    pub idempotent: bool,
    pub room_id: ::std::string::String,
}
///`RuntimeDescribeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct RuntimeDescribeParams(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for RuntimeDescribeParams {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<RuntimeDescribeParams>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: RuntimeDescribeParams) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for RuntimeDescribeParams {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`RuntimeDescribeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct RuntimeDescribeResult {
    pub authority_epoch: i64,
    pub capabilities: ::std::vec::Vec<::std::string::String>,
    pub instance_id: ::std::string::String,
    pub profile_id: ::std::string::String,
    pub session_create: SessionCreateDescriptor,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skin: ::std::option::Option<SkinPayload>,
}
///`SecretRequestParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SecretRequestParams {
    pub env_var: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub metadata: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    pub prompt: ::std::string::String,
    pub session_id: ::std::string::String,
}
/**One create-time transcript row (``session_history._coerce_seed_history``); ``text`` is the
legacy alias of ``content``; only ``display_kind: "hidden"`` is accepted from the wire. Clients
forward stored rows verbatim (``_row_id``, ``timestamp``, …) and the coercer drops what it does
not use, so the row stays open.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SeedMessage {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub content: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_kind: ::std::option::Option<::std::string::String>,
    pub role: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
}
/**``gateway/session_usage.py::account_usage``: the account blocks of ``/usage``. ``lines``: the
route's provider plan limits. ``nous_lines``: the Nous balance whenever Nous is signed in on the
profile, after them (headed as a separate account off a Nous route). ``nous_route``: the route is
Nous inference, so the ``/topup`` CTA applies. ``nous_usage``: on a Nous route, the same account
read's dollar model, so the CLI draws its two bars without reading the account again.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionAccountUsage {
    pub lines: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub nous_lines: ::std::vec::Vec<::std::string::String>,
    pub nous_route: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nous_usage: ::std::option::Option<NousUsageDollars>,
}
///`SessionAccountUsageParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionAccountUsageParams {
    pub session_id: ::std::string::String,
}
///`SessionActivateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionActivateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub omit_messages: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionActivateResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionActivateResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub auto_continue: ::std::option::Option<AutoContinue>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hydrating: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub inflight: ::std::option::Option<InflightTurn>,
    pub info: SessionLiveInfo,
    pub message_count: i64,
    pub messages: ::std::vec::Vec<TranscriptMessage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub messages_omitted: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub open_requests: ::std::option::Option<::std::vec::Vec<OpenRequestEntry>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_approval: ::std::option::Option<PendingApproval>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_connection: ::std::option::Option<ConnectionRequestPayload>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub queued: ::std::option::Option<QueuedPrompt>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resumed: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub running: ::std::option::Option<bool>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stored_session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub todo_state: ::std::option::Option<TodoState>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_started_at: ::std::option::Option<f64>,
}
///``server._session_live_item``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionActiveItem {
    pub current: bool,
    pub id: ::std::string::String,
    pub last_active: f64,
    pub message_count: i64,
    pub model: ::std::string::String,
    pub preview: ::std::string::String,
    pub session_key: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
    pub started_at: f64,
    pub status: LiveSessionStatus,
    pub title: ::std::string::String,
}
///`SessionActiveListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionActiveListParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current_session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`SessionActiveListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionActiveListResult {
    pub sessions: ::std::vec::Vec<SessionActiveItem>,
}
///``session_id`` (or its ``session_key`` alias) is a live runtime id first, else a stored id / key / title.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionArchiveParams {
    #[serde(default = "defaults::default_bool::<true>")]
    pub archived: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_key: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for SessionArchiveParams {
    fn default() -> Self {
        Self {
            archived: defaults::default_bool::<true>(),
            profile: Default::default(),
            session_id: Default::default(),
            session_key: Default::default(),
        }
    }
}
///`SessionArchiveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionArchiveResult {
    pub archived: bool,
    pub session_key: ::std::string::String,
}
///`SessionAutomationParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionAutomationParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub args: ::std::option::Option<::std::vec::Vec<::serde_json::Value>>,
    pub call: ::std::string::String,
    pub kind: SessionAutomationParamsKind,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kwargs: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    pub session_id: ::std::string::String,
}
///`SessionAutomationParamsKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SessionAutomationParamsKind {
    #[serde(rename = "goal")]
    Goal,
    #[serde(rename = "loop")]
    Loop,
    #[serde(rename = "heartbeat")]
    Heartbeat,
}
impl ::std::fmt::Display for SessionAutomationParamsKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Goal => f.write_str("goal"),
            Self::Loop => f.write_str("loop"),
            Self::Heartbeat => f.write_str("heartbeat"),
        }
    }
}
impl ::std::str::FromStr for SessionAutomationParamsKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "goal" => Ok(Self::Goal),
            "loop" => Ok(Self::Loop),
            "heartbeat" => Ok(Self::Heartbeat),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SessionAutomationParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SessionAutomationParamsKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``gateway/session_viewer_automation.py``: the manager's persisted state after the call (its own
JSON, ``null`` when none) and the call's value, or the refusal main's manager raised.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionAutomationResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<
        ::std::collections::HashMap<::std::string::String, ::std::string::String>,
    >,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub state: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::session_automation_result_value")]
    pub value: ::serde_json::Value,
}
///`SessionBranchParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionBranchParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idempotency_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionBranchResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionBranchResult {
    pub info: SessionLiveInfo,
    pub message_count: i64,
    pub messages: ::std::vec::Vec<TranscriptMessage>,
    pub parent: ::std::string::String,
    pub session_id: ::std::string::String,
    pub stored_session_id: ::std::string::String,
    pub title: ::std::string::String,
}
///`SessionBranchStoredParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionBranchStoredParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idempotency_key: ::std::option::Option<::std::string::String>,
    pub parent_session_id: SessionBranchStoredParamsParentSessionId,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
}
///`SessionBranchStoredParamsParentSessionId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SessionBranchStoredParamsParentSessionId(::std::string::String);
impl ::std::ops::Deref for SessionBranchStoredParamsParentSessionId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SessionBranchStoredParamsParentSessionId>
for ::std::string::String {
    fn from(value: SessionBranchStoredParamsParentSessionId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SessionBranchStoredParamsParentSessionId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SessionBranchStoredParamsParentSessionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for SessionBranchStoredParamsParentSessionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SessionBranchStoredParamsParentSessionId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`SessionBranchStoredResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionBranchStoredResult {
    pub info: SessionLiveInfo,
    pub message_count: i64,
    pub messages_omitted: bool,
    pub session_id: ::std::string::String,
    pub stored_session_id: ::std::string::String,
}
///`SessionBranchWholeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionBranchWholeParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idempotency_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionBranchWholeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionBranchWholeResult {
    pub info: SessionLiveInfo,
    pub message_count: i64,
    pub messages_omitted: bool,
    pub parent: ::std::string::String,
    pub session_id: ::std::string::String,
    pub stored_session_id: ::std::string::String,
    pub title: ::std::string::String,
}
///`SessionCloseParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionCloseParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionCloseResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionCloseResult {
    pub closed: bool,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub messages: ::std::vec::Vec<::std::string::String>,
}
///`SessionCompressParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionCompressParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub focus_topic: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
/**In-process: the before/after summary + replacement transcript. Compute host: its result passes
through (hence open) with ``turn_isolation``; a lock held elsewhere answers ``compressed: false``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionCompressResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub after_messages: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub after_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub before_messages: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub before_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub compressed: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub host_ack: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub info: ::std::option::Option<SessionLiveInfo>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub lock_held: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub messages: ::std::option::Option<::std::vec::Vec<TranscriptMessage>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub removed: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub summary: ::std::option::Option<CompressionSummary>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_isolation: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<Usage>,
}
///`SessionContextBreakdownParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionContextBreakdownParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
/**``agent.context_breakdown.compute_session_context_breakdown`` (empty categories before the agent builds)
plus the per-file context manifest (empty until the agent exists).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionContextBreakdownResult {
    pub categories: ::std::vec::Vec<ContextCategory>,
    pub context_estimated: bool,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub context_files: ::std::vec::Vec<ContextFileSource>,
    pub context_max: i64,
    pub context_percent: i64,
    pub context_source: ::std::string::String,
    pub context_used: i64,
    pub estimated_total: i64,
    pub model: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt_cache: ::std::option::Option<PromptCacheWindow>,
}
///``subgoal.add`` reads ``text``; ``subgoal.remove`` reads the 1-based ``index``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionControlArgs {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub index: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
}
///``_dispatch_envelope`` — the command result's user-visible envelope, every key always present.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionControlDispatch {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub display: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub notice: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub output: ::std::option::Option<::std::string::String>,
    #[serde(rename = "type", deserialize_with = "::std::option::Option::deserialize")]
    pub type_: ::std::option::Option<::std::string::String>,
}
/**``action`` is validated by the handler (unknown / gate actions answer ``4004``), so it stays a
string on the wire; ``SessionControlAction`` lists the accepted set.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionControlParams {
    pub action: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub args: ::std::option::Option<SessionControlArgs>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionControlReadParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionControlReadParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionControlReadResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionControlReadResult {
    pub control: SessionControlSnapshot,
}
///`SessionControlResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionControlResult {
    pub control: SessionControlSnapshot,
    pub dispatch: SessionControlDispatch,
}
/**``_snapshot_control`` — ``revision`` is a hash of the visible state (``""`` when empty);
``updated_at`` is the newest persisted timestamp (``0`` when none).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionControlSnapshot {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub goal: ::std::option::Option<GoalSnapshot>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub heartbeat: ::std::option::Option<HeartbeatSnapshot>,
    #[serde(rename = "loop", deserialize_with = "::std::option::Option::deserialize")]
    pub loop_: ::std::option::Option<LoopSnapshot>,
    pub revision: ::std::string::String,
    pub updated_at: f64,
}
///`SessionControlUpdatePayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionControlUpdatePayload {
    pub control: SessionControlSnapshot,
}
///`SessionCorrectionParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionCorrectionParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    pub text: ::std::string::String,
}
///`SessionCorrectionResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionCorrectionResult {
    pub status: CorrectionStatus,
    pub text: ::std::string::String,
}
///`SessionCreateDescriptor`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionCreateDescriptor {
    pub parameters: ::std::vec::Vec<::std::string::String>,
    pub sources: ::std::vec::Vec<::std::string::String>,
}
///`SessionCreateParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionCreateParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub close_on_disconnect: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd_explicit: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fast: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub follow_profile_config: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub hidden: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idempotency_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub messages: ::std::option::Option<::std::vec::Vec<SeedMessage>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub parent_session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning_effort: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub room_plumbing: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub service_tier: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///`SessionCreateResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionCreateResult {
    pub info: SessionLiveInfo,
    pub message_count: i64,
    pub messages: ::std::vec::Vec<TranscriptMessage>,
    pub session_id: ::std::string::String,
    pub stored_session_id: ::std::string::String,
}
///`SessionCwdSetParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionCwdSetParams {
    pub cwd: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///The refreshed ``session.info`` view (full agent view, or the lazy shape).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionCwdSetResult {
    #[serde(default = "defaults::session_cwd_set_result_approval_mode")]
    pub approval_mode: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credential_warning: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub cwd: ::std::string::String,
    #[serde(default = "defaults::session_cwd_set_result_desktop_contract")]
    pub desktop_contract: SessionCwdSetResultDesktopContract,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub fast: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub lazy: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub mcp_servers: ::std::vec::Vec<McpServerStatus>,
    #[serde(default)]
    pub model: ::std::string::String,
    #[serde(default)]
    pub personality: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub project: ::std::option::Option<ProjectRef>,
    #[serde(default)]
    pub provider: ::std::string::String,
    #[serde(default)]
    pub reasoning_effort: ::std::string::String,
    #[serde(default)]
    pub reasoning_effort_wire: ::std::string::String,
    #[serde(default)]
    pub release_date: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub running: bool,
    #[serde(default)]
    pub service_tier: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub skills: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(default)]
    pub stored_session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub system_prompt: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub terminal_backend: ::std::string::String,
    #[serde(default)]
    pub title: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub tools: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_started_at: ::std::option::Option<f64>,
    #[serde(default = "defaults::session_cwd_set_result_update_behind")]
    pub update_behind: ::serde_json::Value,
    #[serde(default)]
    pub update_command: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<Usage>,
    #[serde(default)]
    pub version: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub yolo: bool,
}
impl ::std::default::Default for SessionCwdSetResult {
    fn default() -> Self {
        Self {
            approval_mode: defaults::session_cwd_set_result_approval_mode(),
            branch: Default::default(),
            credential_warning: Default::default(),
            cwd: Default::default(),
            desktop_contract: defaults::session_cwd_set_result_desktop_contract(),
            fast: Default::default(),
            lazy: Default::default(),
            mcp_servers: Default::default(),
            model: Default::default(),
            personality: Default::default(),
            profile_name: Default::default(),
            project: Default::default(),
            provider: Default::default(),
            reasoning_effort: Default::default(),
            reasoning_effort_wire: Default::default(),
            release_date: Default::default(),
            running: Default::default(),
            service_tier: Default::default(),
            skills: Default::default(),
            stored_session_id: Default::default(),
            system_prompt: Default::default(),
            terminal_backend: Default::default(),
            title: Default::default(),
            tools: Default::default(),
            turn_started_at: Default::default(),
            update_behind: defaults::session_cwd_set_result_update_behind(),
            update_command: Default::default(),
            usage: Default::default(),
            version: Default::default(),
            yolo: Default::default(),
        }
    }
}
///`SessionCwdSetResultDesktopContract`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum SessionCwdSetResultDesktopContract {
    Integer(i64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for SessionCwdSetResultDesktopContract {
    fn default() -> Self {
        SessionCwdSetResultDesktopContract::Null
    }
}
impl ::std::convert::From<i64> for SessionCwdSetResultDesktopContract {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///``session_id`` is the STORED id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionDeleteParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionDeleteResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionDeleteResult {
    pub deleted: ::std::string::String,
}
///`SessionDetachParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionDetachParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub end_reason: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    pub subscription_id: ::std::string::String,
}
///`SessionDetachResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionDetachResult {
    pub detached: bool,
    pub session_id: ::std::string::String,
    pub subscription_id: ::std::string::String,
}
///`SessionEventsSinceParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionEventsSinceParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_seen: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub replay_epoch: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionEventsSinceResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionEventsSinceResult {
    pub count: i64,
    pub epoch: ::std::string::String,
    pub events: ::std::vec::Vec<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    pub latest_seq: i64,
    pub open_requests: ::std::vec::Vec<OpenRequestEntry>,
    pub truncated: bool,
}
///`SessionEventsStatsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionEventsStatsParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///``event_replay.replay_stats``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionEventsStatsResult {
    pub bytes: i64,
    pub events: i64,
    pub max_bytes_per_session: i64,
    pub max_bytes_process: i64,
    pub max_per_session: i64,
    pub sessions: i64,
}
///``format``: json (default) / md / markdown / html / snapshot (``normalize_save_format``).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionExportParams {
    #[serde(default = "defaults::session_export_params_format")]
    pub format: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub redact: bool,
    pub session_id: ::std::string::String,
}
/**``gateway/session_tui_ops.py::export_session``: the rendered ``/save`` body and its default
file name. The client writes it (the gateway may be remote); nothing is written on the host.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionExportResult {
    pub content: ::std::string::String,
    pub filename: ::std::string::String,
    pub format: ::std::string::String,
}
///`SessionForeignIdParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionForeignIdParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`SessionForeignImportResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionForeignImportResult {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub already_imported: bool,
    pub session_id: ::std::string::String,
}
///`SessionForeignListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionForeignListParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub offset: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<ForeignSource>,
}
///``unreadable`` counts logs on this page that failed to parse.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionForeignListResult {
    pub host: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub next_offset: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub sessions: ::std::vec::Vec<ForeignSessionRow>,
    #[serde(default)]
    pub unreadable: i64,
}
///Bounded to the last 40 turns / 8000 chars each; ``already_imported`` is the local id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionForeignPreviewResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub already_imported: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub messages: ::std::vec::Vec<ForeignTurn>,
    #[serde(default)]
    pub total: i64,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub truncated: bool,
}
///`SessionHistoryParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionHistoryParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionHistoryResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionHistoryResult {
    pub count: i64,
    pub messages: ::std::vec::Vec<TranscriptMessage>,
}
///`SessionInterruptParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionInterruptParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub expected_hosted_task_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resume: ::std::option::Option<bool>,
    pub session_id: ::std::string::String,
}
///`SessionInterruptResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionInterruptResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub interrupted: ::std::option::Option<bool>,
    pub status: InterruptStatus,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_isolation: ::std::option::Option<bool>,
}
///`SessionListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionListParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub include_hidden: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///`SessionListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionListResult {
    pub sessions: ::std::vec::Vec<SessionListRow>,
}
/**``methods_session._session_row_summary``; ``resolved_id`` only on a title lookup that followed a
compression lineage to its tip.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionListRow {
    pub id: ::std::string::String,
    #[serde(
        rename = "_lineage_root_id",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub lineage_root_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub live_message_count: ::std::option::Option<i64>,
    #[serde(default)]
    pub message_count: i64,
    #[serde(default)]
    pub preview: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resolved_id: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub source: ::std::string::String,
    #[serde(default)]
    pub started_at: f64,
    #[serde(default)]
    pub title: ::std::string::String,
}
/**``tui_gateway/server.py::_session_info`` — the ``session.info`` event and the ``info`` field of
``session.create`` / ``session.resume`` / ``session.activate`` results.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionLiveInfo {
    #[serde(default = "defaults::session_live_info_approval_mode")]
    pub approval_mode: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credential_warning: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub cwd: ::std::string::String,
    #[serde(default = "defaults::session_live_info_desktop_contract")]
    pub desktop_contract: SessionLiveInfoDesktopContract,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub fast: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub lazy: ::std::option::Option<bool>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub mcp_servers: ::std::vec::Vec<McpServerStatus>,
    #[serde(default)]
    pub model: ::std::string::String,
    #[serde(default)]
    pub personality: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub project: ::std::option::Option<ProjectRef>,
    #[serde(default)]
    pub provider: ::std::string::String,
    #[serde(default)]
    pub reasoning_effort: ::std::string::String,
    #[serde(default)]
    pub reasoning_effort_wire: ::std::string::String,
    #[serde(default)]
    pub release_date: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub running: bool,
    #[serde(default)]
    pub service_tier: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub skills: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(default)]
    pub stored_session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub system_prompt: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub terminal_backend: ::std::string::String,
    #[serde(default)]
    pub title: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub tools: ::std::collections::HashMap<
        ::std::string::String,
        ::std::vec::Vec<::std::string::String>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_started_at: ::std::option::Option<f64>,
    #[serde(default = "defaults::session_live_info_update_behind")]
    pub update_behind: ::serde_json::Value,
    #[serde(default)]
    pub update_command: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<Usage>,
    #[serde(default)]
    pub version: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub yolo: bool,
}
impl ::std::default::Default for SessionLiveInfo {
    fn default() -> Self {
        Self {
            approval_mode: defaults::session_live_info_approval_mode(),
            branch: Default::default(),
            credential_warning: Default::default(),
            cwd: Default::default(),
            desktop_contract: defaults::session_live_info_desktop_contract(),
            fast: Default::default(),
            lazy: Default::default(),
            mcp_servers: Default::default(),
            model: Default::default(),
            personality: Default::default(),
            profile_name: Default::default(),
            project: Default::default(),
            provider: Default::default(),
            reasoning_effort: Default::default(),
            reasoning_effort_wire: Default::default(),
            release_date: Default::default(),
            running: Default::default(),
            service_tier: Default::default(),
            skills: Default::default(),
            stored_session_id: Default::default(),
            system_prompt: Default::default(),
            terminal_backend: Default::default(),
            title: Default::default(),
            tools: Default::default(),
            turn_started_at: Default::default(),
            update_behind: defaults::session_live_info_update_behind(),
            update_command: Default::default(),
            usage: Default::default(),
            version: Default::default(),
            yolo: Default::default(),
        }
    }
}
///`SessionLiveInfoDesktopContract`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum SessionLiveInfoDesktopContract {
    Integer(i64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for SessionLiveInfoDesktopContract {
    fn default() -> Self {
        SessionLiveInfoDesktopContract::Null
    }
}
impl ::std::convert::From<i64> for SessionLiveInfoDesktopContract {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///`SessionMostRecentParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionMostRecentParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`SessionMostRecentResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionMostRecentResult {
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
/**``operation`` + ``payload`` are validated by ``persistence.authority.runtime.parse_mutation``;
``expected_generation`` is required for delete/rewind/reset/branch/model/compress/reasoning/workspace.
``reasoning`` (``{effort}``) and ``workspace`` (``{cwd}``, refused ``session_busy`` mid-turn) rewrite
the session's frozen policy: session-scope ``/reasoning`` and Desktop's Move to project. ``edit_policy``
(``{policy}``: ask / workspace_session / session) is an ACP session's edit approval (main's ACP modes).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionMutateParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub expected_generation: ::std::option::Option<i64>,
    pub expected_revision: i64,
    pub operation: ::std::string::String,
    pub payload: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    pub request_id: ::std::string::String,
    pub session_id: ::std::string::String,
}
/**The committed mutation receipt plus the operation's projection (``title``, ``archived``,
``branched_session_id``, compress ``status``/``lines``, …). ``revision`` is absent only on a
read-only compress preview.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionMutateResult {
    pub operation: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub revision: ::std::option::Option<i64>,
    pub session_id: ::std::string::String,
}
///`SessionOwner`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionOwner {
    pub session_id: SessionOwnerSessionId,
    #[serde(rename = "type")]
    pub type_: SessionOwnerType,
}
///`SessionOwnerSessionId`
#[derive(::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[serde(transparent)]
pub struct SessionOwnerSessionId(::std::string::String);
impl ::std::ops::Deref for SessionOwnerSessionId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SessionOwnerSessionId> for ::std::string::String {
    fn from(value: SessionOwnerSessionId) -> Self {
        value.0
    }
}
impl ::std::str::FromStr for SessionOwnerSessionId {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value)
    }
}
impl ::std::convert::TryFrom<&str> for SessionOwnerSessionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        if value.chars().count() < 1usize {
            return Err("shorter than 1 characters".into());
        }
        Ok(Self(value.to_string()))
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SessionOwnerSessionId {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        ::std::convert::TryFrom::try_from(value.as_str())
    }
}
impl<'de> ::serde::Deserialize<'de> for SessionOwnerSessionId {
    fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        ::std::convert::TryFrom::try_from(
                ::std::string::String::deserialize(deserializer)?,
            )
            .map_err(|e: self::error::ConversionError| {
                <D::Error as ::serde::de::Error>::custom(e.to_string())
            })
    }
}
///`SessionOwnerType`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SessionOwnerType {
    #[serde(rename = "session")]
    Session,
}
impl ::std::fmt::Display for SessionOwnerType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Session => f.write_str("session"),
        }
    }
}
impl ::std::str::FromStr for SessionOwnerType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "session" => Ok(Self::Session),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SessionOwnerType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SessionOwnerType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Any method addressed at one live session.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
/**Exactly one of ``filters`` (``older_than_days``, ``source`` and ``PruneCriteria`` fields, as
``hermes sessions prune`` builds them) or ``never_active_days`` (``--never-active``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionPruneParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub filters: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub never_active_days: ::std::option::Option<f64>,
}
///`SessionPruneResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionPruneResult {
    pub deleted: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub routing_deleted: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skipped: ::std::option::Option<i64>,
}
///``session_lifecycle._announce_session_reclaimed`` (broadcast).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionReclaimedPayload {
    pub reason: ::std::string::String,
    pub session_id: ::std::string::String,
    pub stored_session_id: ::std::string::String,
}
///``session_id`` is the STORED id (or an exact title); the reply's ``session_id`` is the runtime id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionResumeParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub close_on_disconnect: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub defer_history: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub eager_build: bool,
    #[serde(default = "defaults::default_bool::<true>")]
    pub inline_images: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub lazy: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub omit_messages: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
}
///``server._hydrate_resume_history``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionResumeProgressPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message_count: ::std::option::Option<i64>,
    pub phase: ::std::string::String,
    pub status: ResumePhaseStatus,
}
///`SessionResumeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionResumeResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub auto_continue: ::std::option::Option<AutoContinue>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hydrating: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub inflight: ::std::option::Option<InflightTurn>,
    pub info: SessionLiveInfo,
    pub message_count: i64,
    pub messages: ::std::vec::Vec<TranscriptMessage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub messages_omitted: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub open_requests: ::std::option::Option<::std::vec::Vec<OpenRequestEntry>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_approval: ::std::option::Option<PendingApproval>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pending_connection: ::std::option::Option<ConnectionRequestPayload>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub queued: ::std::option::Option<QueuedPrompt>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resumed: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub running: ::std::option::Option<bool>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stored_session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub todo_state: ::std::option::Option<TodoState>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub turn_started_at: ::std::option::Option<f64>,
}
///`SessionSaveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionSaveParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///Under turn isolation the compute host's result passes through verbatim.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionSaveResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub file: ::std::option::Option<::std::string::String>,
}
/**Handlers that look a live session up with ``_sessions.get(params.get("session_id"))``: an
absent / unknown id falls back to the launch profile's config, so it is never required.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionScoped {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///``session_id`` is a live runtime id first, else a stored id / key / title.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionSetHiddenParams {
    pub hidden: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionSetHiddenResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionSetHiddenResult {
    pub hidden: bool,
    pub session_key: ::std::string::String,
}
/**``gateway/session_usage.py::usage_stats``: session-cumulative counters (the agent's ``session_*``),
context / compressor figures, rolling latency and throughput, rate-limit state, live subagents.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionStats {
    pub active_subagents: i64,
    pub api_calls: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub avg_latency_s: ::std::option::Option<f64>,
    pub cache_read_tokens: i64,
    pub cache_write_tokens: i64,
    pub completion_tokens: i64,
    pub compression_count: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub config_context_length: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_length: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_source: ::std::option::Option<::std::string::String>,
    pub context_tokens: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fallback_model: ::std::option::Option<::std::string::String>,
    pub input_tokens: i64,
    pub last_prompt_tokens: i64,
    pub last_turn_tokens: i64,
    pub model: ::std::string::String,
    pub output_tokens: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_gauge: ::std::option::Option<PlanGauge>,
    pub prompt_tokens: i64,
    pub provider: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rate_limit: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    pub reasoning_tokens: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tokens_per_s: ::std::option::Option<f64>,
    pub total_tokens: i64,
}
///`SessionStatsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionStatsParams {
    pub session_id: ::std::string::String,
}
///`SessionStatusParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionStatusParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionStatusResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionStatusResult {
    pub output: ::std::string::String,
}
///`SessionTitleParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionTitleParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///``prompt_turn._invoke_agent`` ``_on_session_title`` hook.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionTitlePayload {
    pub session_id: ::std::string::String,
    pub title: ::std::string::String,
}
///`SessionTitleResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionTitleResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pending: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_key: ::std::option::Option<::std::string::String>,
    pub title: ::std::string::String,
}
///`SessionUndoParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionUndoParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub intent: ::std::option::Option<UndoIntent>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`SessionUndoResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionUndoResult {
    pub removed: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub undo_hint: ::std::option::Option<UndoRollbackHint>,
}
///`SessionUsageParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionUsageParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
/**``usage``: the status-bar view (``server._get_usage``), sent by the embedded backend's ticker
(``server._start_usage_ticker``) and by a canonical local viewer's gateway after every API call
and at turn end (``gateway/session_usage.py::usage_frame``). Read this.

Deprecated: the top-level session-cumulative counters (``usage_stats``, the ``session.stats``
dict) that the gateway frame also carries. They are kept for existing readers; new readers use
``usage``, or ``session.stats`` for the raw counters. The embedded ticker never sends them.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionUsagePayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub active_subagents: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub api_calls: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub avg_latency_s: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cache_read_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cache_write_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub completion_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub compression_count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub config_context_length: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_length: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub fallback_model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub input_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_prompt_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_turn_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub output_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_gauge: ::std::option::Option<PlanGauge>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub prompt_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rate_limit: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tokens_per_s: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<Usage>,
}
///`SessionUsageResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SessionUsageResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub active_subagents: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub avg_latency_s: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub avg_tps: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cache_hit_pct: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cache_read: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cache_write: ::std::option::Option<i64>,
    #[serde(default)]
    pub calls: i64,
    #[serde(default)]
    pub completion: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub compressions: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_estimated: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_max: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_percent: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_used: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cost_status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cost_usd: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credits_lines: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credits_usage_window: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dev_credits_spent_micros: ::std::option::Option<i64>,
    #[serde(default)]
    pub input: i64,
    #[serde(default)]
    pub model: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub nous_route: ::std::option::Option<bool>,
    #[serde(default)]
    pub output: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_gauge: ::std::option::Option<PlanGauge>,
    #[serde(default)]
    pub prompt: i64,
    #[serde(default)]
    pub reasoning: i64,
    #[serde(default)]
    pub total: i64,
}
///`SessionWorkspaceMoveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionWorkspaceMoveParams {
    pub cwd: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_key: ::std::string::String,
}
///`SessionWorkspaceMoveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SessionWorkspaceMoveResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub branch: ::std::option::Option<::std::string::String>,
    pub cwd: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub git_repo_root: ::std::option::Option<::std::string::String>,
}
///`SetupBeat`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SetupBeat {
    #[serde(rename = "name")]
    Name,
    #[serde(rename = "theme")]
    Theme,
    #[serde(rename = "layout")]
    Layout,
    #[serde(rename = "connectors")]
    Connectors,
    #[serde(rename = "plugins")]
    Plugins,
    #[serde(rename = "tour")]
    Tour,
    #[serde(rename = "build")]
    Build,
}
impl ::std::fmt::Display for SetupBeat {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Name => f.write_str("name"),
            Self::Theme => f.write_str("theme"),
            Self::Layout => f.write_str("layout"),
            Self::Connectors => f.write_str("connectors"),
            Self::Plugins => f.write_str("plugins"),
            Self::Tour => f.write_str("tour"),
            Self::Build => f.write_str("build"),
        }
    }
}
impl ::std::str::FromStr for SetupBeat {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "name" => Ok(Self::Name),
            "theme" => Ok(Self::Theme),
            "layout" => Ok(Self::Layout),
            "connectors" => Ok(Self::Connectors),
            "plugins" => Ok(Self::Plugins),
            "tour" => Ok(Self::Tour),
            "build" => Ok(Self::Build),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SetupBeat {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SetupBeat {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``card`` is the beat's data (``agent/onboarding_flow.py::BEATS``): name, theme, connectors and
plugins have their own shape; layout, tour and build carry ``options``. ``tool_call_id`` is the
setup_beat call the card belongs to: only that transcript row draws it.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupBeatRequestParams {
    pub beat: SetupBeat,
    pub card: SetupBeatRequestParamsCard,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub question: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_call_id: ::std::option::Option<::std::string::String>,
}
///`SetupBeatRequestParamsCard`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SetupBeatRequestParamsCard {
    #[serde(flatten)]
    pub subtype_0: ::std::option::Option<SetupNameCard>,
    #[serde(flatten)]
    pub subtype_1: ::std::option::Option<SetupThemeCard>,
    #[serde(flatten)]
    pub subtype_2: ::std::option::Option<SetupOptionsCard>,
    #[serde(flatten)]
    pub subtype_3: ::std::option::Option<SetupConnectorsCard>,
    #[serde(flatten)]
    pub subtype_4: ::std::option::Option<SetupPluginsCard>,
}
/**``answer`` holds the shown beat's picks; ids must be one of the card's options (the backend
rejects any other answer). ``said`` is composer text typed while the name card waited: the name.
``wrote_instead``: the user sent a message instead of answering; the backend ends the turn and the
client sends that message as the next one. A response with none of these, or none within 300 s,
closes the card unanswered.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupBeatResult {
    #[serde(default = "defaults::setup_beat_result_answer")]
    pub answer: SetupBeatResultAnswer,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub said: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub wrote_instead: bool,
}
impl ::std::default::Default for SetupBeatResult {
    fn default() -> Self {
        Self {
            answer: defaults::setup_beat_result_answer(),
            said: Default::default(),
            wrote_instead: Default::default(),
        }
    }
}
///`SetupBeatResultAnswer`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum SetupBeatResultAnswer {
    SetupNameAnswer(SetupNameAnswer),
    SetupThemeAnswer(SetupThemeAnswer),
    SetupLayoutAnswer(SetupLayoutAnswer),
    SetupConnectorsAnswer(SetupConnectorsAnswer),
    SetupPluginsAnswer(SetupPluginsAnswer),
    SetupTourAnswer(SetupTourAnswer),
    SetupBuildAnswer(SetupBuildAnswer),
    Null,
}
impl ::std::default::Default for SetupBeatResultAnswer {
    fn default() -> Self {
        SetupBeatResultAnswer::Null
    }
}
impl ::std::convert::From<SetupNameAnswer> for SetupBeatResultAnswer {
    fn from(value: SetupNameAnswer) -> Self {
        Self::SetupNameAnswer(value)
    }
}
impl ::std::convert::From<SetupThemeAnswer> for SetupBeatResultAnswer {
    fn from(value: SetupThemeAnswer) -> Self {
        Self::SetupThemeAnswer(value)
    }
}
impl ::std::convert::From<SetupLayoutAnswer> for SetupBeatResultAnswer {
    fn from(value: SetupLayoutAnswer) -> Self {
        Self::SetupLayoutAnswer(value)
    }
}
impl ::std::convert::From<SetupConnectorsAnswer> for SetupBeatResultAnswer {
    fn from(value: SetupConnectorsAnswer) -> Self {
        Self::SetupConnectorsAnswer(value)
    }
}
impl ::std::convert::From<SetupPluginsAnswer> for SetupBeatResultAnswer {
    fn from(value: SetupPluginsAnswer) -> Self {
        Self::SetupPluginsAnswer(value)
    }
}
impl ::std::convert::From<SetupTourAnswer> for SetupBeatResultAnswer {
    fn from(value: SetupTourAnswer) -> Self {
        Self::SetupTourAnswer(value)
    }
}
impl ::std::convert::From<SetupBuildAnswer> for SetupBeatResultAnswer {
    fn from(value: SetupBuildAnswer) -> Self {
        Self::SetupBuildAnswer(value)
    }
}
///`SetupBuildAnswer`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupBuildAnswer {
    pub build: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
}
///`SetupConnectorsAnswer`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupConnectorsAnswer {
    pub connected: ::std::vec::Vec<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub newly_connected: ::std::vec::Vec<::std::string::String>,
}
///`SetupConnectorsCard`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupConnectorsCard {
    pub suggested: ::std::vec::Vec<::std::string::String>,
}
///`SetupLayoutAnswer`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupLayoutAnswer {
    pub layout: ::std::string::String,
}
///`SetupNameAnswer`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupNameAnswer {
    pub name: ::std::string::String,
}
///`SetupNameCard`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SetupNameCard {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub suggested: ::std::option::Option<::std::string::String>,
}
///`SetupOption`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupOption {
    pub id: ::std::string::String,
    pub label: ::std::string::String,
}
///`SetupOptionsCard`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupOptionsCard {
    pub options: ::std::vec::Vec<SetupOption>,
}
///`SetupPluginsAnswer`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupPluginsAnswer {
    pub installed: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
}
///`SetupPluginsCard`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupPluginsCard {
    pub plugins: ::std::vec::Vec<::std::string::String>,
}
///``hermes_cli/free_tier_bootstrap.py::SetupRecord.as_payload``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupReadyPayload {
    #[serde(default)]
    pub error: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_code: ::std::option::Option<::std::string::String>,
    pub finished_at: f64,
    pub free_tier_account: bool,
    pub free_tier_route: bool,
    pub has_identity: bool,
    pub inference_provider: ::std::string::String,
    pub other_providers: bool,
    pub provider_configured: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub retry_after: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub retryable: ::std::option::Option<bool>,
}
///`SetupRuntimeCheckParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SetupRuntimeCheckParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
}
/**``ok=False`` + ``error`` when the resolved model can't be served; ``free_tier_route`` says the
selected route is the welcome host.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupRuntimeCheckResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub free_tier_route: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
}
/**``provider_configured`` is the loose answer; the boot record's fields (``ready``,
``free_tier_account``, ``free_tier_route``, ``other_providers``, ``inference_provider``) ride along
on the launch profile. An unknown ``profile`` answers ``ok=False`` + ``error``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SetupStatusResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub free_tier_account: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub free_tier_route: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub inference_provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ok: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub other_providers: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider_configured: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ready: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub retry_after: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub retryable: ::std::option::Option<bool>,
}
///`SetupThemeAnswer`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SetupThemeAnswer {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub accent: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mode: ::std::option::Option<::std::string::String>,
}
///`SetupThemeCard`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupThemeCard {
    pub picker: ::std::string::String,
}
///`SetupTourAnswer`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SetupTourAnswer {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
    pub tour: ::std::string::String,
}
/**The focused profile's ``telemetry.shared_metrics`` opt-ins. ``send`` is never true while
``enabled`` is false; ``decided`` = either key is written in config.yaml (the shipped defaults
are not an answer) and it is not a ``reask``: an "off" from before the type-ahead fix, offered
once more with the reason.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsConsentResult {
    pub decided: bool,
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub reask: bool,
    pub send: bool,
}
///`SharedMetricsDesktopActionDay`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopActionDay {
    pub action: ::std::string::String,
    pub count: i64,
    pub via: SharedMetricsDesktopActionDayVia,
}
///`SharedMetricsDesktopActionDayVia`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SharedMetricsDesktopActionDayVia {
    #[serde(rename = "click")]
    Click,
    #[serde(rename = "menu")]
    Menu,
    #[serde(rename = "palette")]
    Palette,
    #[serde(rename = "shortcut")]
    Shortcut,
}
impl ::std::fmt::Display for SharedMetricsDesktopActionDayVia {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Click => f.write_str("click"),
            Self::Menu => f.write_str("menu"),
            Self::Palette => f.write_str("palette"),
            Self::Shortcut => f.write_str("shortcut"),
        }
    }
}
impl ::std::str::FromStr for SharedMetricsDesktopActionDayVia {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "click" => Ok(Self::Click),
            "menu" => Ok(Self::Menu),
            "palette" => Ok(Self::Palette),
            "shortcut" => Ok(Self::Shortcut),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SharedMetricsDesktopActionDayVia {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for SharedMetricsDesktopActionDayVia {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**One finished UTC day of Desktop use, aggregated on the client. ``day`` (YYYY-MM-DD) only latches
a resend and is never recorded; the raw counts are bucketed by the backend.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopDailyParams {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub actions: ::std::vec::Vec<SharedMetricsDesktopActionDay>,
    #[serde(default)]
    pub bot_count: i64,
    pub day: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub modes: ::std::vec::Vec<SharedMetricsDesktopModeDay>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`SharedMetricsDesktopDailyResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopDailyResult {
    pub recorded: bool,
}
/**``signal`` quick_close|cancelled|setting_off_default|rage_click|undo|feature_disabled; ``target`` a
closed code-defined id for that signal (area, flow, action, undo path, feature toggle); ``setting`` a
config key for setting_off_default only (the value is never sent — the backend compares it to the
default).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopDislikeParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub setting: ::std::option::Option<::std::string::String>,
    pub signal: ::std::string::String,
    #[serde(default)]
    pub target: ::std::string::String,
}
/**``area`` is a Desktop surface id (``command_palette``, ``terminal_pane``, ``settings_<view>`` …);
the backend collapses anything outside its closed set to ``other``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopFeatureUseParams {
    pub area: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
/**``kind`` notice_dismissed|error_toast|renderer_crash|backend_disconnect|slow_frame; ``detail`` a
closed code-defined word for that kind (notice id, error category, crash reason, drop reason, frame
duration bucket), never message text.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopFrictionParams {
    pub detail: ::std::string::String,
    pub kind: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///Long animation frames counted in one duration bucket while the window was visible.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopLongFrameCount {
    pub bucket: SharedMetricsDesktopLongFrameCountBucket,
    pub count: i64,
}
///`SharedMetricsDesktopLongFrameCountBucket`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SharedMetricsDesktopLongFrameCountBucket {
    #[serde(rename = "50ms_to_100ms")]
    X50msTo100ms,
    #[serde(rename = "100ms_to_250ms")]
    X100msTo250ms,
    #[serde(rename = "250ms_to_1s")]
    X250msTo1s,
    #[serde(rename = "1s_to_5s")]
    X1sTo5s,
    #[serde(rename = "gte_5s")]
    Gte5s,
}
impl ::std::fmt::Display for SharedMetricsDesktopLongFrameCountBucket {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::X50msTo100ms => f.write_str("50ms_to_100ms"),
            Self::X100msTo250ms => f.write_str("100ms_to_250ms"),
            Self::X250msTo1s => f.write_str("250ms_to_1s"),
            Self::X1sTo5s => f.write_str("1s_to_5s"),
            Self::Gte5s => f.write_str("gte_5s"),
        }
    }
}
impl ::std::str::FromStr for SharedMetricsDesktopLongFrameCountBucket {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "50ms_to_100ms" => Ok(Self::X50msTo100ms),
            "100ms_to_250ms" => Ok(Self::X100msTo250ms),
            "250ms_to_1s" => Ok(Self::X250msTo1s),
            "1s_to_5s" => Ok(Self::X1sTo5s),
            "gte_5s" => Ok(Self::Gte5s),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SharedMetricsDesktopLongFrameCountBucket {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for SharedMetricsDesktopLongFrameCountBucket {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**One finished UTC day's long-frame histogram and visible window time, aggregated on the client.
``day`` (YYYY-MM-DD) only latches a resend and is never recorded.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopLongFramesParams {
    pub day: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub frames: ::std::vec::Vec<SharedMetricsDesktopLongFrameCount>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub visible_ms: f64,
}
///`SharedMetricsDesktopModeDay`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopModeDay {
    #[serde(default)]
    pub active_ms: f64,
    #[serde(default)]
    pub messages_sent: i64,
    pub mode: SharedMetricsDesktopModeDayMode,
}
///`SharedMetricsDesktopModeDayMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SharedMetricsDesktopModeDayMode {
    #[serde(rename = "bots")]
    Bots,
    #[serde(rename = "sessions")]
    Sessions,
}
impl ::std::fmt::Display for SharedMetricsDesktopModeDayMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Bots => f.write_str("bots"),
            Self::Sessions => f.write_str("sessions"),
        }
    }
}
impl ::std::str::FromStr for SharedMetricsDesktopModeDayMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "bots" => Ok(Self::Bots),
            "sessions" => Ok(Self::Sessions),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SharedMetricsDesktopModeDayMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SharedMetricsDesktopModeDayMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``step`` a Desktop first-run step id; ``event`` reached|completed|abandoned.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsDesktopOnboardingParams {
    pub event: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub step: ::std::string::String,
}
///``send`` is ignored unless ``enabled``; ``first_run`` marks the Desktop first-run answer.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsSetParams {
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub first_run: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub send: bool,
}
/**``command`` is the raw typed name (no leading ``/``, no args); the backend canonicalizes it
against the published registry. ``session_id`` scopes the count to that session's profile.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsSlashCommandParams {
    pub command: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///`SharedMetricsSlashCommandResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsSlashCommandResult {
    pub ok: bool,
}
/**``elapsed_ms`` = the client's own launch (TUI process start / Desktop app start) to ready
(TUI gateway ready / Desktop backend attached), measured once per launch by the client. The
client names its surface because a Desktop may attach to a URL/cloud backend where
``HERMES_DESKTOP`` is unset; without it the backend falls back to its own client detection.
``launch_id`` is an opaque per-launch token the backend latches on (never recorded), so a
reconnect re-sending the same launch counts once while a new launch counts again.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsStartupLatencyParams {
    pub elapsed_ms: f64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub launch_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub surface: ::std::option::Option<SharedMetricsStartupLatencyParamsSurface>,
}
///`SharedMetricsStartupLatencyParamsSurface`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SharedMetricsStartupLatencyParamsSurface {
    #[serde(rename = "desktop_attach")]
    DesktopAttach,
    #[serde(rename = "tui")]
    Tui,
}
impl ::std::fmt::Display for SharedMetricsStartupLatencyParamsSurface {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::DesktopAttach => f.write_str("desktop_attach"),
            Self::Tui => f.write_str("tui"),
        }
    }
}
impl ::std::str::FromStr for SharedMetricsStartupLatencyParamsSurface {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "desktop_attach" => Ok(Self::DesktopAttach),
            "tui" => Ok(Self::Tui),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SharedMetricsStartupLatencyParamsSurface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String>
for SharedMetricsStartupLatencyParamsSurface {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`SharedMetricsStartupLatencyResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsStartupLatencyResult {
    pub ok: bool,
}
/**One Desktop PACKAGED self-update (electron-updater / App Installer / Store). Source-checkout
hand-offs run ``hermes update`` and are counted from its receipt, never here. Raw words; the
backend buckets them: ``outcome`` success|failed|noop|refused, ``failed_stage``
download|verify|apply|restart, ``mechanism`` the updater strategy kind, ``duration_ms`` wall
time, ``from_commit_date`` the updated-from build's commit time (epoch seconds) when known.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsUpdateRunParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub duration_ms: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub failed_stage: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub from_commit_date: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mechanism: ::std::option::Option<::std::string::String>,
    pub outcome: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`SharedMetricsUpdateRunResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SharedMetricsUpdateRunResult {
    pub ok: bool,
}
///`ShellExecParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ShellExecParams {
    pub command: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`ShellExecResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ShellExecResult {
    pub code: i64,
    pub stderr: ::std::string::String,
    pub stdout: ::std::string::String,
}
///``methods_prompt._spawn_side_agent``: ``{task_id, **extra, text}``; btw adds ``question``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SideAgentCompletePayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub question: ::std::option::Option<::std::string::String>,
    pub task_id: ::std::string::String,
    pub text: ::std::string::String,
}
///`SideAgentParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SideAgentParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    pub text: ::std::string::String,
}
///``hermes_cli.skills_hub.browse_skills`` row.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SkillBrowseItem {
    #[serde(default)]
    pub description: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub identifier: ::std::option::Option<::std::string::String>,
    #[serde(default)]
    pub name: ::std::string::String,
    #[serde(default)]
    pub source: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub trust: ::std::option::Option<::std::string::String>,
}
///`SkillCatalogEntry`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SkillCatalogEntry {
    #[serde(default = "defaults::skill_catalog_entry_origin")]
    pub origin: ::std::string::String,
    #[serde(default)]
    pub usage: i64,
}
impl ::std::default::Default for SkillCatalogEntry {
    fn default() -> Self {
        Self {
            origin: defaults::skill_catalog_entry_origin(),
            usage: Default::default(),
        }
    }
}
///`SkillCommandRef`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SkillCommandRef {
    #[serde(default)]
    pub description: ::std::string::String,
    pub name: ::std::string::String,
}
///`SkillHubHit`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SkillHubHit {
    pub description: ::std::string::String,
    pub name: ::std::string::String,
}
///``hermes_cli.skills_hub.inspect_skill``; ``{}`` when the identifier resolves nowhere.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SkillInspectInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub description: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub identifier: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skill_md_preview: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tags: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`SkillsAction`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SkillsAction {
    #[serde(rename = "list")]
    List,
    #[serde(rename = "search")]
    Search,
    #[serde(rename = "install")]
    Install,
    #[serde(rename = "browse")]
    Browse,
    #[serde(rename = "inspect")]
    Inspect,
}
impl ::std::fmt::Display for SkillsAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::List => f.write_str("list"),
            Self::Search => f.write_str("search"),
            Self::Install => f.write_str("install"),
            Self::Browse => f.write_str("browse"),
            Self::Inspect => f.write_str("inspect"),
        }
    }
}
impl ::std::str::FromStr for SkillsAction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "list" => Ok(Self::List),
            "search" => Ok(Self::Search),
            "install" => Ok(Self::Install),
            "browse" => Ok(Self::Browse),
            "inspect" => Ok(Self::Inspect),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SkillsAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SkillsAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``query`` is the search text / hub identifier / browse page (digits); ``page`` / ``page_size``
apply to ``browse``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SkillsManageParams {
    #[serde(default = "defaults::skills_manage_params_action")]
    pub action: SkillsAction,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub page: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub page_size: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub query: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for SkillsManageParams {
    fn default() -> Self {
        Self {
            action: defaults::skills_manage_params_action(),
            page: Default::default(),
            page_size: Default::default(),
            profile: Default::default(),
            query: Default::default(),
        }
    }
}
/**Shape follows the action: ``list`` → ``skills`` (category → names); ``search`` → ``results``;
``install`` → ``installed`` + ``name``; ``browse`` → ``items`` + paging; ``inspect`` → ``info``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SkillsManageResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub info: ::std::option::Option<SkillInspectInfo>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub installed: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub items: ::std::option::Option<::std::vec::Vec<SkillBrowseItem>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub page: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub results: ::std::option::Option<::std::vec::Vec<SkillHubHit>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub skills: ::std::option::Option<
        ::std::collections::HashMap<
            ::std::string::String,
            ::std::vec::Vec<::std::string::String>,
        >,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total_pages: ::std::option::Option<i64>,
}
///``agent.skill_commands.reload_skills``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SkillsReloadDiff {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub added: ::std::vec::Vec<SkillCommandRef>,
    #[serde(default)]
    pub commands: i64,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub removed: ::std::vec::Vec<SkillCommandRef>,
    #[serde(default)]
    pub total: i64,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub unchanged: ::std::vec::Vec<::std::string::String>,
}
/**``session_id`` binds the rescan to that session's profile and workspace (project skills);
``profile`` scopes a session-less rescan.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SkillsReloadParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///`SkillsReloadResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SkillsReloadResult {
    pub output: ::std::string::String,
    pub result: SkillsReloadDiff,
}
/**``tui_gateway/change_watcher.py::resolve_skin`` — the resolved active skin (``HermesSkin``).
``{}`` when the skin engine failed to load. Colour maps are token → colour string.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SkinPayload {
    #[serde(default)]
    pub banner_hero: ::std::string::String,
    #[serde(default)]
    pub banner_logo: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub branding: ::std::collections::HashMap<
        ::std::string::String,
        ::std::string::String,
    >,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub colors: ::std::collections::HashMap<
        ::std::string::String,
        ::std::string::String,
    >,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub dark_colors: ::std::collections::HashMap<
        ::std::string::String,
        ::std::string::String,
    >,
    #[serde(default)]
    pub description: ::std::string::String,
    #[serde(default)]
    pub help_header: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::collections::HashMap::is_empty")]
    pub light_colors: ::std::collections::HashMap<
        ::std::string::String,
        ::std::string::String,
    >,
    #[serde(default)]
    pub name: ::std::string::String,
    #[serde(default)]
    pub tool_prefix: ::std::string::String,
}
///`SlashExecParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SlashExecParams {
    pub command: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
/**Plain worker/plugin text in ``output`` (+ ``warning``), or — when the command was rerouted to
``command.dispatch`` — that method's directive fields with ``type`` set.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SlashExecResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub notice: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub output: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target: ::std::option::Option<::std::string::String>,
    #[serde(rename = "type", skip_serializing_if = "::std::option::Option::is_none")]
    pub type_: ::std::option::Option<DispatchType>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub warning: ::std::option::Option<::std::string::String>,
}
///Index row (``server._append_spawn_tree_index``) or a legacy file scan.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SpawnTreeEntry {
    #[serde(default)]
    pub count: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub finished_at: ::std::option::Option<f64>,
    #[serde(default)]
    pub label: ::std::string::String,
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
}
///`SpawnTreeListParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SpawnTreeListParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub cross_session: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub limit: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///`SpawnTreeListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SpawnTreeListResult {
    pub entries: ::std::vec::Vec<SpawnTreeEntry>,
}
///`SpawnTreeLoadParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SpawnTreeLoadParams {
    pub path: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///The snapshot file as written by ``spawn_tree.save`` (open: the file is the contract).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SpawnTreeLoadResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub finished_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub subagents: ::std::vec::Vec<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
}
///`SpawnTreeSaveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SpawnTreeSaveParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub finished_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    pub subagents: ::std::vec::Vec<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
}
///`SpawnTreeSaveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SpawnTreeSaveResult {
    pub path: ::std::string::String,
    pub session_id: ::std::string::String,
}
///Source identity returned by the browser upload route, checked against the live profile.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StagedFileUpload {
    pub install_id: ::std::string::String,
    pub path: ::std::string::String,
    pub profile_home: ::std::string::String,
}
///``server._status_update`` and the direct emitters (goal / loop / heartbeat / process).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StatusUpdatePayload {
    pub kind: ::std::string::String,
    pub text: ::std::string::String,
}
///`SteerStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SteerStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "rejected")]
    Rejected,
}
impl ::std::fmt::Display for SteerStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Rejected => f.write_str("rejected"),
        }
    }
}
impl ::std::str::FromStr for SteerStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "rejected" => Ok(Self::Rejected),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SteerStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SteerStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`StoredTranscriptParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StoredTranscriptParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cursor: ::std::option::Option<::std::string::String>,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub inline_images: bool,
    #[serde(default = "defaults::default_u64::<i64, 100>")]
    pub limit: i64,
    #[serde(default = "defaults::stored_transcript_params_order")]
    pub order: StoredTranscriptParamsOrder,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subagent_id: ::std::option::Option<::std::string::String>,
}
///`StoredTranscriptParamsOrder`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum StoredTranscriptParamsOrder {
    #[serde(rename = "oldest")]
    Oldest,
    #[serde(rename = "latest")]
    Latest,
}
impl ::std::fmt::Display for StoredTranscriptParamsOrder {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Oldest => f.write_str("oldest"),
            Self::Latest => f.write_str("latest"),
        }
    }
}
impl ::std::str::FromStr for StoredTranscriptParamsOrder {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "oldest" => Ok(Self::Oldest),
            "latest" => Ok(Self::Latest),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for StoredTranscriptParamsOrder {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StoredTranscriptParamsOrder {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::default::Default for StoredTranscriptParamsOrder {
    fn default() -> Self {
        StoredTranscriptParamsOrder::Oldest
    }
}
///`StoredTranscriptResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StoredTranscriptResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub available: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub child_session_id: ::std::option::Option<::std::string::String>,
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub next_cursor: ::std::option::Option<::std::string::String>,
    pub reset: bool,
    pub rows: ::std::vec::Vec<StoredTranscriptRow>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub running: ::std::option::Option<bool>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subagent_id: ::std::option::Option<::std::string::String>,
}
/**``row_kind: 'message'`` is a ``session.resume`` ``display_messages`` row. ``row_kind: 'compaction'``
is a compaction handoff at its position: ``role: 'system'``, ``text`` the summary a reader sees (not
the parts written for the model), ``compacted_messages``, ``timestamp`` and the stored ``row_id``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StoredTranscriptRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub args: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub compacted_messages: ::std::option::Option<i64>,
    #[serde(default = "defaults::stored_transcript_row_content")]
    pub content: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_kind: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::stored_transcript_row_display_metadata")]
    pub display_metadata: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub labels: ::std::option::Option<::std::vec::Vec<ToolLabel>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning: ::std::option::Option<::std::string::String>,
    pub role: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub row_id: ::std::option::Option<i64>,
    pub row_kind: StoredTranscriptRowRowKind,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timestamp: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_call_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub truncated: ::std::option::Option<bool>,
}
///`StoredTranscriptRowRowKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum StoredTranscriptRowRowKind {
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "compaction")]
    Compaction,
}
impl ::std::fmt::Display for StoredTranscriptRowRowKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Message => f.write_str("message"),
            Self::Compaction => f.write_str("compaction"),
        }
    }
}
impl ::std::str::FromStr for StoredTranscriptRowRowKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "message" => Ok(Self::Message),
            "compaction" => Ok(Self::Compaction),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for StoredTranscriptRowRowKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for StoredTranscriptRowRowKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``prompt_turn._invoke_agent._stream`` (message.delta: ``text`` + optional ``rendered``),
``agent_callbacks._agent_cbs`` (reasoning.delta / thinking.delta), ``tool_progress._progress_reasoning``
(reasoning.available). ``verbose`` rides only when the session's verbose reasoning mode is on.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct StreamDeltaPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub rendered: ::std::option::Option<::std::string::String>,
    pub text: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub verbose: ::std::option::Option<bool>,
}
/**``tool_progress._progress_subagent`` — every ``subagent.*`` frame; identity fields are optional
because older emitters omit them and the TUI spawn tree falls back to flat rendering.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubagentEventPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub api_calls: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub child_session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub delegation_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub depth: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub duration_seconds: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files_read: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub files_written: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    pub goal: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub input_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub output_tail: ::std::option::Option<::std::vec::Vec<SubagentOutputTailEntry>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub output_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub parent_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning_tokens: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<SubagentStatus>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subagent_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub summary: ::std::option::Option<::std::string::String>,
    pub task_count: i64,
    pub task_index: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_count: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_preview: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub toolsets: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`SubagentIdParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubagentIdParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    pub subagent_id: ::std::string::String,
}
///`SubagentInterruptResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubagentInterruptResult {
    pub found: bool,
    pub subagent_id: ::std::string::String,
}
///``delegations``: recently failed async delegation tasks for the session (durable store), newest first.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SubagentListResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub delegations: ::std::vec::Vec<FailedDelegation>,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub subagents: ::std::vec::Vec<SubagentSnapshot>,
}
///``tools/delegate_tool_results.py::_extract_output_tail`` row.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubagentOutputTailEntry {
    pub is_error: bool,
    pub preview: ::std::string::String,
    pub tool: ::std::string::String,
}
///`SubagentRosterEntry`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubagentRosterEntry {
    #[serde(default)]
    pub background: i64,
    pub session_id: ::std::string::String,
    #[serde(default)]
    pub subagents: i64,
}
///`SubagentRosterResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SubagentRosterResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub sessions: ::std::vec::Vec<SubagentRosterEntry>,
}
///``methods_subagents._SUBAGENT_SNAPSHOT_FIELDS`` projection of one live child record.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubagentSnapshot {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub accepting_steer: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub child_session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub delegation_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub depth: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub goal: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub last_tool: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub model: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub parent_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub started_at: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<SubagentStatus>,
    pub subagent_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_count: ::std::option::Option<i64>,
}
/**Lifecycle of one delegated child (``tools/delegate_tool_child_run.py``); ``failed`` /
``error`` / ``timeout`` / ``interrupted`` / ``completed`` are terminal.*/
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SubagentStatus {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "timeout")]
    Timeout,
    #[serde(rename = "interrupted")]
    Interrupted,
}
impl ::std::fmt::Display for SubagentStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Queued => f.write_str("queued"),
            Self::Running => f.write_str("running"),
            Self::Completed => f.write_str("completed"),
            Self::Failed => f.write_str("failed"),
            Self::Error => f.write_str("error"),
            Self::Timeout => f.write_str("timeout"),
            Self::Interrupted => f.write_str("interrupted"),
        }
    }
}
impl ::std::str::FromStr for SubagentStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "queued" => Ok(Self::Queued),
            "running" => Ok(Self::Running),
            "completed" => Ok(Self::Completed),
            "failed" => Ok(Self::Failed),
            "error" => Ok(Self::Error),
            "timeout" => Ok(Self::Timeout),
            "interrupted" => Ok(Self::Interrupted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SubagentStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SubagentStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`SubagentSteerParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubagentSteerParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    pub subagent_id: ::std::string::String,
    pub text: ::std::string::String,
}
///``queued`` is not ``delivered``: a child past its final tool batch surfaces ``missed_steer``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubagentSteerResult {
    pub status: SteerStatus,
    pub subagent_id: ::std::string::String,
    pub text: ::std::string::String,
}
///``available`` is false while the child has no live transcript yet (or it was cleaned up).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubagentTailResult {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub available: bool,
    pub subagent_id: ::std::string::String,
    #[serde(default)]
    pub text: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub truncated: bool,
}
///`SubscriptionChangeEffect`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SubscriptionChangeEffect {
    #[serde(rename = "charge_now")]
    ChargeNow,
    #[serde(rename = "scheduled")]
    Scheduled,
    #[serde(rename = "no_op")]
    NoOp,
    #[serde(rename = "blocked")]
    Blocked,
}
impl ::std::fmt::Display for SubscriptionChangeEffect {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::ChargeNow => f.write_str("charge_now"),
            Self::Scheduled => f.write_str("scheduled"),
            Self::NoOp => f.write_str("no_op"),
            Self::Blocked => f.write_str("blocked"),
        }
    }
}
impl ::std::str::FromStr for SubscriptionChangeEffect {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "charge_now" => Ok(Self::ChargeNow),
            "scheduled" => Ok(Self::Scheduled),
            "no_op" => Ok(Self::NoOp),
            "blocked" => Ok(Self::Blocked),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SubscriptionChangeEffect {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SubscriptionChangeEffect {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///Either a target tier (downgrade / same-price change) or ``cancel`` (period-end cancellation).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SubscriptionChangeParams {
    #[serde(default, skip_serializing_if = "::std::ops::Not::not")]
    pub cancel: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subscription_type_id: ::std::option::Option<::std::string::String>,
}
///`SubscriptionContext`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum SubscriptionContext {
    #[serde(rename = "personal")]
    Personal,
    #[serde(rename = "team")]
    Team,
}
impl ::std::fmt::Display for SubscriptionContext {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Personal => f.write_str("personal"),
            Self::Team => f.write_str("team"),
        }
    }
}
impl ::std::str::FromStr for SubscriptionContext {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "personal" => Ok(Self::Personal),
            "team" => Ok(Self::Team),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SubscriptionContext {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SubscriptionContext {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`SubscriptionPreviewParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SubscriptionPreviewParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subscription_type_id: ::std::option::Option<::std::string::String>,
}
///``_serialize_subscription_preview`` on success; ``effect`` drives the confirm copy.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubscriptionPreviewResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actor: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub amount_due_now_cents: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current_tier_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current_tier_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effect: ::std::option::Option<SubscriptionChangeEffect>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub effective_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub monthly_credits_delta: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub payload: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portal_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recovery: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::subscription_preview_result_retry_after")]
    pub retry_after: SubscriptionPreviewResultRetryAfter,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target_tier_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target_tier_name: ::std::option::Option<::std::string::String>,
}
///`SubscriptionPreviewResultRetryAfter`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum SubscriptionPreviewResultRetryAfter {
    Integer(i64),
    Number(f64),
    Null,
}
impl ::std::default::Default for SubscriptionPreviewResultRetryAfter {
    fn default() -> Self {
        SubscriptionPreviewResultRetryAfter::Null
    }
}
impl ::std::convert::From<i64> for SubscriptionPreviewResultRetryAfter {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for SubscriptionPreviewResultRetryAfter {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///``_serialize_subscription_state``; the view's fallback emits only ``ok / logged_in / error``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubscriptionStateResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub can_change_plan: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context: ::std::option::Option<SubscriptionContext>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub current: ::std::option::Option<CurrentSubscription>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub is_admin: ::std::option::Option<bool>,
    pub logged_in: bool,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub org_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub org_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_usage: ::std::option::Option<PlanUsage>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portal_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub role: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tiers: ::std::option::Option<::std::vec::Vec<SubscriptionTierOption>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub usage: ::std::option::Option<UsageModel>,
}
///`SubscriptionTierOption`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubscriptionTierOption {
    pub dollars_per_month_display: ::std::string::String,
    pub is_current: bool,
    pub is_enabled: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub monthly_credits: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    pub tier_id: ::std::string::String,
    pub tier_order: i64,
}
///`SubscriptionUpgradeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SubscriptionUpgradeParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idempotency_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subscription_type_id: ::std::option::Option<::std::string::String>,
}
/**The money route: ``status`` separates a completed upgrade from an SCA / decline that must
finish in the portal at ``recovery_url``; ``idempotency_key`` is echoed (also on error) so a
retry reuses it.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SubscriptionUpgradeResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actor: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub code: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub idempotency_key: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub ok: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub payload: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub portal_url: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recovery: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub recovery_url: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::subscription_upgrade_result_retry_after")]
    pub retry_after: SubscriptionUpgradeResultRetryAfter,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub target_tier_name: ::std::option::Option<::std::string::String>,
}
///`SubscriptionUpgradeResultRetryAfter`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum SubscriptionUpgradeResultRetryAfter {
    Integer(i64),
    Number(f64),
    Null,
}
impl ::std::default::Default for SubscriptionUpgradeResultRetryAfter {
    fn default() -> Self {
        SubscriptionUpgradeResultRetryAfter::Null
    }
}
impl ::std::convert::From<i64> for SubscriptionUpgradeResultRetryAfter {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
impl ::std::convert::From<f64> for SubscriptionUpgradeResultRetryAfter {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}
///Original command, redacted server-side before any password-injection rewrite.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SudoRequestParams {
    #[serde(default)]
    pub command: ::std::string::String,
    pub session_id: ::std::string::String,
}
///`SystemBatteryParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct SystemBatteryParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`SystemBatteryResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct SystemBatteryResult {
    pub available: bool,
    #[serde(default = "defaults::system_battery_result_category")]
    pub category: BatteryCategory,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub percent: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plugged: ::std::option::Option<bool>,
}
/**The side agent runs detached; its answer lands on the parent session as an event carrying
this ``task_id``.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TaskIdResult {
    pub task_id: ::std::string::String,
}
///`TerminalClosePayload`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalClosePayload {
    pub process_id: ::std::string::String,
}
///``session_notifications`` process_registry.on_output.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalOutputPayload {
    pub chunk: ::std::string::String,
    pub process_id: ::std::string::String,
}
///`TerminalResizeParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalResizeParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cols: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
}
///`TerminalResizeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TerminalResizeResult {
    pub cols: i64,
}
///``tools/set_theme_tool.py`` values; accent is a swatch id, ``theme`` or ``#rrggbb``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ThemeApplyRequestParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub accent: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub layout: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mode: ::std::option::Option<ThemeMode>,
    pub session_id: ::std::string::String,
}
///`ThemeMode`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ThemeMode {
    #[serde(rename = "light")]
    Light,
    #[serde(rename = "dark")]
    Dark,
    #[serde(rename = "system")]
    System,
}
impl ::std::fmt::Display for ThemeMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Light => f.write_str("light"),
            Self::Dark => f.write_str("dark"),
            Self::System => f.write_str("system"),
        }
    }
}
impl ::std::str::FromStr for ThemeMode {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            "system" => Ok(Self::System),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ThemeMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ThemeMode {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ThemePickRequestParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ThemePickRequestParams {
    pub picker: ThemePicker,
    pub session_id: ::std::string::String,
}
/**``picked`` once the user chose (already applied); ``cancelled`` when the card was dismissed. A response
with neither is a cancel.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ThemePickResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cancelled: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub picked: ::std::option::Option<ThemeValues>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub said: ::std::option::Option<::std::string::String>,
}
///`ThemePicker`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ThemePicker {
    #[serde(rename = "accent")]
    Accent,
    #[serde(rename = "layout")]
    Layout,
}
impl ::std::fmt::Display for ThemePicker {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Accent => f.write_str("accent"),
            Self::Layout => f.write_str("layout"),
        }
    }
}
impl ::std::str::FromStr for ThemePicker {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "accent" => Ok(Self::Accent),
            "layout" => Ok(Self::Layout),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ThemePicker {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ThemePicker {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///What the renderer applied. ``accent`` is a swatch id, ``custom:#rrggbb``, or null for the theme's own.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct ThemeValues {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub accent: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub layout: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub mode: ::std::option::Option<ThemeMode>,
}
///``tools/tip_tool.py``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TipShowPayload {
    pub selector: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub side: ::std::option::Option<::std::string::String>,
    pub text: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///``tool_progress._normalize_todo_state``: the authoritative todo snapshot.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TodoState {
    pub revision: i64,
    pub todos: ::std::vec::Vec<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
}
///``tool_progress._normalize_todo_state`` — full task snapshot.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TodoUpdatedPayload {
    pub revision: i64,
    pub todos: ::std::vec::Vec<::serde_json::Value>,
}
///``tool_progress._on_tool_complete``; ``todos``/``revision`` merged in for the todo tools.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolCompletePayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub args: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub duration_s: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub image_path: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub inline_diff: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub labels: ::std::option::Option<::std::vec::Vec<ToolLabel>>,
    pub name: ::std::string::String,
    #[serde(default = "defaults::tool_complete_payload_result")]
    pub result: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub result_text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub revision: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub summary: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub todos: ::std::option::Option<::std::vec::Vec<::serde_json::Value>>,
    pub tool_id: ::std::string::String,
}
///``agent_callbacks`` tool_gen_callback.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolGeneratingPayload {
    pub name: ::std::string::String,
}
/**``tools.tool_labels.ToolLabel`` — what one call executed through the tool_search bridge is,
in words. Clients render ``text`` (or ``app``/``action`` in their own columns) and never parse
the tool name themselves.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolLabel {
    pub action: ::std::string::String,
    pub app: ::std::string::String,
    pub emoji: ::std::string::String,
    pub kind: ToolLabelKind,
    pub name: ::std::string::String,
    #[serde(default)]
    pub preview: ::std::string::String,
    pub text: ::std::string::String,
}
///Which surface one inner call of a bridged ``tool_call`` runs on.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ToolLabelKind {
    #[serde(rename = "connector")]
    Connector,
    #[serde(rename = "mcp")]
    Mcp,
    #[serde(rename = "tool")]
    Tool,
}
impl ::std::fmt::Display for ToolLabelKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Connector => f.write_str("connector"),
            Self::Mcp => f.write_str("mcp"),
            Self::Tool => f.write_str("tool"),
        }
    }
}
impl ::std::str::FromStr for ToolLabelKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "connector" => Ok(Self::Connector),
            "mcp" => Ok(Self::Mcp),
            "tool" => Ok(Self::Tool),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ToolLabelKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ToolLabelKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``tool_progress._progress_output_risk``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolOutputRiskPayload {
    pub findings: ::std::vec::Vec<::std::string::String>,
    pub name: ::std::string::String,
    pub redacted: bool,
    pub risk: ::std::string::String,
    pub tool_id: ::std::string::String,
}
/**``agent.tool_progress_relay.tool_progress_payload`` — an MCP server's
``notifications/progress`` for a running call, throttled to one per 500 ms per call.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolProgressPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub message: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub percent: ::std::option::Option<i64>,
    pub progress: f64,
    pub tool_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total: ::std::option::Option<f64>,
}
///`ToolShowRow`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolShowRow {
    pub description: ::std::string::String,
    pub name: ::std::string::String,
}
///`ToolShowSection`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolShowSection {
    pub name: ::std::string::String,
    pub tools: ::std::vec::Vec<ToolShowRow>,
}
/**``tool_progress._on_tool_start`` (+ ``agent_callbacks._mirror_subagent_to_child`` rows with
``preview`` and empty ``args``). ``todos``/``revision`` are NOT set by the emitter; kept optional
because tool.start rows may pass through connector redaction unchanged.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolStartPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub args: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub args_text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub labels: ::std::option::Option<::std::vec::Vec<ToolLabel>>,
    pub name: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub preview: ::std::option::Option<::std::string::String>,
    pub tool_id: ::std::string::String,
}
///`ToolsAction`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ToolsAction {
    #[serde(rename = "enable")]
    Enable,
    #[serde(rename = "disable")]
    Disable,
}
impl ::std::fmt::Display for ToolsAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Enable => f.write_str("enable"),
            Self::Disable => f.write_str("disable"),
        }
    }
}
impl ::std::str::FromStr for ToolsAction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "enable" => Ok(Self::Enable),
            "disable" => Ok(Self::Disable),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ToolsAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ToolsAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`ToolsChange`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolsChange {
    pub connector: ::std::string::String,
    pub disabled_tools: ::std::vec::Vec<::std::string::String>,
    #[serde(rename = "type")]
    pub type_: ToolsChangeType,
}
///`ToolsChangeType`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum ToolsChangeType {
    #[serde(rename = "tools")]
    Tools,
}
impl ::std::fmt::Display for ToolsChangeType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Tools => f.write_str("tools"),
        }
    }
}
impl ::std::str::FromStr for ToolsChangeType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "tools" => Ok(Self::Tools),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for ToolsChangeType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for ToolsChangeType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``names`` are toolset keys or ``server:tool`` MCP targets; with ``session_id`` the live session's
profile is authoritative and its agent is rebuilt.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolsConfigureParams {
    pub action: ToolsAction,
    pub names: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
///`ToolsConfigureResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolsConfigureResult {
    pub changed: ::std::vec::Vec<::std::string::String>,
    pub enabled_toolsets: ::std::vec::Vec<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub info: ::std::option::Option<SessionLiveInfo>,
    pub missing_servers: ::std::vec::Vec<::std::string::String>,
    pub reset: bool,
    pub unknown: ::std::vec::Vec<::std::string::String>,
}
///`ToolsShowResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolsShowResult {
    pub sections: ::std::vec::Vec<ToolShowSection>,
    pub total: i64,
}
///`ToolsetEntry`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolsetEntry {
    #[serde(default)]
    pub description: ::std::string::String,
    #[serde(default = "defaults::default_bool::<true>")]
    pub enabled: bool,
    #[serde(default)]
    pub label: ::std::string::String,
    pub name: ::std::string::String,
    #[serde(default)]
    pub tool_count: i64,
}
/**One row of ``methods_tools._toolset_rows``; ``tools`` only when the caller asked for them
(``tools.list``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolsetRow {
    pub description: ::std::string::String,
    pub enabled: bool,
    pub name: ::std::string::String,
    pub tool_count: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tools: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
}
///`ToolsetsListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ToolsetsListResult {
    pub toolsets: ::std::vec::Vec<ToolsetRow>,
}
///Which built-in tour ``start`` without steps runs.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum TourPreset {
    #[serde(rename = "quick")]
    Quick,
    #[serde(rename = "full")]
    Full,
}
impl ::std::fmt::Display for TourPreset {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Quick => f.write_str("quick"),
            Self::Full => f.write_str("full"),
        }
    }
}
impl ::std::str::FromStr for TourPreset {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "quick" => Ok(Self::Quick),
            "full" => Ok(Self::Full),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for TourPreset {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for TourPreset {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``tools/tour_tool.py`` field set.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TourRequestParams {
    pub action: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub preset: ::std::option::Option<TourPreset>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub selector: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub side: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub step_index: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub steps: ::std::option::Option<::std::vec::Vec<TourStep>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub surface: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
///`TourStep`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct TourStep {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub selector: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub side: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub title: ::std::option::Option<::std::string::String>,
}
/**One transcript row as the gateway PROJECTS it for renderers (``session_history._project_history``):
``text``, display-only ``timestamp`` / ``display_kind`` / ``display_metadata``, the durable ``row_id``
rewind targets, and for tool rows raw ``content``, ``tool_call_id``, ``name``, ``context`` and ``args``.
Assistant detail sidecars (``reasoning``, …) ride as extra keys.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct TranscriptMessage {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub args: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
    #[serde(default = "defaults::transcript_message_content")]
    pub content: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub display_kind: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::transcript_message_display_metadata")]
    pub display_metadata: ::serde_json::Value,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub labels: ::std::option::Option<::std::vec::Vec<ToolLabel>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reasoning: ::std::option::Option<::std::string::String>,
    pub role: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub row_id: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub timestamp: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tool_call_id: ::std::option::Option<::std::string::String>,
}
///``prompt_turn._result_status``.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum TurnStatus {
    #[serde(rename = "complete")]
    Complete,
    #[serde(rename = "error")]
    Error,
    #[serde(rename = "interrupted")]
    Interrupted,
}
impl ::std::fmt::Display for TurnStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Complete => f.write_str("complete"),
            Self::Error => f.write_str("error"),
            Self::Interrupted => f.write_str("interrupted"),
        }
    }
}
impl ::std::str::FromStr for TurnStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "complete" => Ok(Self::Complete),
            "error" => Ok(Self::Error),
            "interrupted" => Ok(Self::Interrupted),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for TurnStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for TurnStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`UiMetaConflict`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UiMetaConflict {
    #[serde(default)]
    pub actual: i64,
    #[serde(default = "defaults::ui_meta_conflict_expected")]
    pub expected: ::serde_json::Value,
}
impl ::std::default::Default for UiMetaConflict {
    fn default() -> Self {
        Self {
            actual: Default::default(),
            expected: defaults::ui_meta_conflict_expected(),
        }
    }
}
///`UndoIntent`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum UndoIntent {
    #[serde(rename = "retry")]
    Retry,
    #[serde(rename = "undo")]
    Undo,
}
impl ::std::fmt::Display for UndoIntent {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Retry => f.write_str("retry"),
            Self::Undo => f.write_str("undo"),
        }
    }
}
impl ::std::str::FromStr for UndoIntent {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "retry" => Ok(Self::Retry),
            "undo" => Ok(Self::Undo),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for UndoIntent {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UndoIntent {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``/undo``'s line naming the files the undone turns changed and pointing at ``/rollback``: ``files`` are
the changed paths, ``text`` is the rendered line in the backend's language.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UndoRollbackHint {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub files: ::std::vec::Vec<::std::string::String>,
    pub text: ::std::string::String,
}
///``tui_gateway/server.py::_get_usage`` + ``agent/context_breakdown.py::context_usage_fields``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct Usage {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub active_subagents: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub avg_latency_s: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub avg_tps: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cache_hit_pct: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cache_read: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cache_write: ::std::option::Option<i64>,
    #[serde(default)]
    pub calls: i64,
    #[serde(default)]
    pub completion: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub compressions: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_estimated: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_max: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_percent: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_source: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub context_used: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cost_status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cost_usd: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub dev_credits_spent_micros: ::std::option::Option<i64>,
    #[serde(default)]
    pub input: i64,
    #[serde(default)]
    pub model: ::std::string::String,
    #[serde(default)]
    pub output: i64,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_gauge: ::std::option::Option<PlanGauge>,
    #[serde(default)]
    pub prompt: i64,
    #[serde(default)]
    pub reasoning: i64,
    #[serde(default)]
    pub total: i64,
}
///``_serialize_usage_bar``: one bar, magnitudes pre-formatted; ``pct_used`` only for ``plan``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UsageBar {
    pub fill_fraction: f64,
    pub kind: UsageBarKind,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pct_used: ::std::option::Option<i64>,
    pub remaining_display: ::std::string::String,
    pub spent_display: ::std::string::String,
    pub total_display: ::std::string::String,
}
///`UsageBarKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum UsageBarKind {
    #[serde(rename = "plan")]
    Plan,
    #[serde(rename = "topup")]
    Topup,
}
impl ::std::fmt::Display for UsageBarKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Plan => f.write_str("plan"),
            Self::Topup => f.write_str("topup"),
        }
    }
}
impl ::std::str::FromStr for UsageBarKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "plan" => Ok(Self::Plan),
            "topup" => Ok(Self::Topup),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for UsageBarKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for UsageBarKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
/**``agent/plan_limits.py::LimitHit`` — a usage-window plan's limit: what ran out, when it resets, and
the one-click ways on (switch to a recommended model, use / add credits).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UsageLimit {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credits: ::std::option::Option<UsageLimitCredits>,
    #[serde(default)]
    pub current_model: ::std::string::String,
    pub gauge_id: ::std::string::String,
    pub limit_name: ::std::string::String,
    pub message: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub resets_at_ms: ::std::option::Option<i64>,
    pub scope: ::std::string::String,
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub suggestions: ::std::vec::Vec<UsageLimitSuggestion>,
}
/**``agent/plan_limits.py::CreditsOption`` — ``use_credits`` (turn on Keep going), ``add_credits``, or
``add_credits_and_keep_going`` (both: Keep going is off and there is no balance).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UsageLimitCredits {
    pub action: ::std::string::String,
}
///``agent/plan_limits.py::ModelSuggestion`` — a recommended model that still works past the limit.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UsageLimitSuggestion {
    pub label: ::std::string::String,
    pub model: ::std::string::String,
    pub note: ::std::string::String,
    #[serde(default = "defaults::usage_limit_suggestion_provider")]
    pub provider: ::std::string::String,
}
/**``_serialize_usage_model`` — also embedded as ``usage`` in the billing / subscription states,
where the fail-open form is a bare ``{available: false}`` (no ``ok``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct UsageModel {
    pub available: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub has_topup: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub ok: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_bar: ::std::option::Option<UsageBar>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub plan_name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub renews_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub renews_display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub subscription_remaining_display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub topup_bar: ::std::option::Option<UsageBar>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub topup_remaining_display: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub total_spendable_display: ::std::option::Option<::std::string::String>,
}
/**The answer to any one-string prompt (sudo, secret, vault prompts, desktop bridges):
``''`` means skipped / declined.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ValueResult {
    pub value: ::std::string::String,
}
///``secret`` goes straight into the encrypted store; the result carries only the new id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VaultAddParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<VaultKind>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub label: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub origin: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub secret: ::std::option::Option<
        ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    >,
}
///`VaultAddResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultAddResult {
    pub id: ::std::string::String,
}
///`VaultCodeRequestParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultCodeRequestParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hint: ::std::option::Option<::std::string::String>,
    pub session_id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub site: ::std::option::Option<::std::string::String>,
}
///Metadata-only view (``VaultItemMeta.to_dict`` + ``backend``); never a secret.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultItem {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub allowed_origins: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    pub backend: ::std::string::String,
    #[serde(default)]
    pub created_at: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub has_otp: ::std::option::Option<bool>,
    pub id: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub identifier: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub identifier_type: ::std::option::Option<::std::string::String>,
    pub kind: ::std::string::String,
    pub label: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub origin: ::std::option::Option<::std::string::String>,
}
///`VaultKind`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum VaultKind {
    #[serde(rename = "login")]
    Login,
    #[serde(rename = "payment")]
    Payment,
    #[serde(rename = "address")]
    Address,
}
impl ::std::fmt::Display for VaultKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Login => f.write_str("login"),
            Self::Payment => f.write_str("payment"),
            Self::Address => f.write_str("address"),
        }
    }
}
impl ::std::str::FromStr for VaultKind {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "login" => Ok(Self::Login),
            "payment" => Ok(Self::Payment),
            "address" => Ok(Self::Address),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for VaultKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for VaultKind {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`VaultListResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VaultListResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub items: ::std::vec::Vec<VaultItem>,
}
///`VaultLockParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VaultLockParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`VaultLockResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultLockResult {
    #[serde(default = "defaults::default_bool::<true>")]
    pub locked: bool,
}
impl ::std::default::Default for VaultLockResult {
    fn default() -> Self {
        Self {
            locked: defaults::default_bool::<true>(),
        }
    }
}
///``target`` is the opaque binding the renderer minted for one in-app browser tab.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultPreviewFillParams {
    pub handle: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub target: ::std::string::String,
}
///Counts and the page origin only: never a secret.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultPreviewFillResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error_type: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub filled_fields: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub origin: ::std::option::Option<::std::string::String>,
    pub success: bool,
}
///`VaultRemoveParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VaultRemoveParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`VaultRemoveResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultRemoveResult {
    pub removed: bool,
}
///`VaultSaveLoginRequestParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultSaveLoginRequestParams {
    pub origin: ::std::string::String,
    pub session_id: ::std::string::String,
    pub site: ::std::string::String,
}
///`VaultSource`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultSource {
    pub display_name: ::std::string::String,
    pub enabled: bool,
    pub installed: bool,
    pub name: ::std::string::String,
    pub needs_unlock: bool,
    pub unlocked: bool,
}
///`VaultSourceSetParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VaultSourceSetParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`VaultSourceSetResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultSourceSetResult {
    pub enabled: bool,
    pub name: ::std::string::String,
}
///`VaultSourcesResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VaultSourcesResult {
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub sources: ::std::vec::Vec<VaultSource>,
}
///The master password is consumed by the manager CLI and never stored or logged.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VaultUnlockParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub password: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`VaultUnlockRequestParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultUnlockRequestParams {
    pub backend: ::std::string::String,
    pub display_name: ::std::string::String,
    pub session_id: ::std::string::String,
}
///`VaultUnlockResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VaultUnlockResult {
    pub name: ::std::string::String,
    #[serde(default = "defaults::default_bool::<true>")]
    pub unlocked: bool,
}
///One ``verification_events`` row (``agent/verification_evidence.py``).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VerificationEvidenceRow {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub canonical_command: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub created_at: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub exit_code: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kind: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub output_summary: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub root: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub scope: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub status: ::std::option::Option<::std::string::String>,
}
/**``verification_status()``: ``disabled`` / ``not_applicable`` / ``unverified`` / ``stale`` or the
latest event's own status; ``root`` and friends only once a workspace was identified.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VerificationStatusInfo {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub changed_paths: ::std::option::Option<::std::vec::Vec<::std::string::String>>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub evidence: ::std::option::Option<VerificationEvidenceRow>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub root: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    pub status: ::std::string::String,
}
///`VerificationStatusParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VerificationStatusParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_key: ::std::option::Option<::std::string::String>,
}
///`VerificationStatusResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VerificationStatusResult {
    pub verification: VerificationStatusInfo,
}
///``methods_voice`` voice.record ``on_partial`` — live STT text so far (``stt.streaming``).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VoicePartialPayload {
    pub text: ::std::string::String,
}
///`VoiceRecordAction`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum VoiceRecordAction {
    #[serde(rename = "start")]
    Start,
    #[serde(rename = "stop")]
    Stop,
}
impl ::std::fmt::Display for VoiceRecordAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Start => f.write_str("start"),
            Self::Stop => f.write_str("stop"),
        }
    }
}
impl ::std::str::FromStr for VoiceRecordAction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "start" => Ok(Self::Start),
            "stop" => Ok(Self::Stop),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for VoiceRecordAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for VoiceRecordAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`VoiceRecordParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VoiceRecordParams {
    #[serde(default = "defaults::voice_record_params_action")]
    pub action: VoiceRecordAction,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for VoiceRecordParams {
    fn default() -> Self {
        Self {
            action: defaults::voice_record_params_action(),
            profile: Default::default(),
            session_id: Default::default(),
        }
    }
}
///`VoiceRecordResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VoiceRecordResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    pub status: VoiceRecordStatus,
}
///`VoiceRecordStatus`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum VoiceRecordStatus {
    #[serde(rename = "recording")]
    Recording,
    #[serde(rename = "stopped")]
    Stopped,
    #[serde(rename = "busy")]
    Busy,
}
impl ::std::fmt::Display for VoiceRecordStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Recording => f.write_str("recording"),
            Self::Stopped => f.write_str("stopped"),
            Self::Busy => f.write_str("busy"),
        }
    }
}
impl ::std::str::FromStr for VoiceRecordStatus {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "recording" => Ok(Self::Recording),
            "stopped" => Ok(Self::Stopped),
            "busy" => Ok(Self::Busy),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for VoiceRecordStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for VoiceRecordStatus {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///``methods_voice._vr_on_status``; states come from the recorder (idle / listening / transcribing …).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VoiceStatusPayload {
    pub state: ::std::string::String,
}
///`VoiceToggleAction`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum VoiceToggleAction {
    #[serde(rename = "status")]
    Status,
    #[serde(rename = "on")]
    On,
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "tts")]
    Tts,
}
impl ::std::fmt::Display for VoiceToggleAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Status => f.write_str("status"),
            Self::On => f.write_str("on"),
            Self::Off => f.write_str("off"),
            Self::Tts => f.write_str("tts"),
        }
    }
}
impl ::std::str::FromStr for VoiceToggleAction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "status" => Ok(Self::Status),
            "on" => Ok(Self::On),
            "off" => Ok(Self::Off),
            "tts" => Ok(Self::Tts),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for VoiceToggleAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for VoiceToggleAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`VoiceToggleParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VoiceToggleParams {
    #[serde(default = "defaults::voice_toggle_params_action")]
    pub action: VoiceToggleAction,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
impl ::std::default::Default for VoiceToggleParams {
    fn default() -> Self {
        Self {
            action: defaults::voice_toggle_params_action(),
            profile: Default::default(),
        }
    }
}
/**``methods_voice.py::_voice_status_payload`` (+ the requirements probe on ``status``, the spoken
stop hint on ``on``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VoiceToggleResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub audio_available: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub available: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub details: ::std::option::Option<::std::string::String>,
    pub enabled: bool,
    pub record_key: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stop_hint: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stt_available: ::std::option::Option<bool>,
    pub tts: bool,
}
///``methods_voice._vr_transcript`` / ``_deliver_fd_transcript`` / typed stop phrase in methods_prompt.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct VoiceTranscriptPayload {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub no_speech_limit: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub stop_phrase: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub text: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub typed: ::std::option::Option<bool>,
}
///`VoiceTtsParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VoiceTtsParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub text: ::std::string::String,
}
///`VoiceTtsResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct VoiceTtsResult {
    pub status: ::std::string::String,
}
///`WaitBarrierTarget`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WaitBarrierTarget {
    #[serde(default)]
    pub reason: ::std::string::String,
    pub target: WaitBarrierTargetTarget,
    #[serde(rename = "type")]
    pub type_: WaitBarrierTargetType,
}
///`WaitBarrierTargetTarget`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum WaitBarrierTargetTarget {
    String(::std::string::String),
    Integer(i64),
}
impl ::std::fmt::Display for WaitBarrierTargetTarget {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Self::String(x) => x.fmt(f),
            Self::Integer(x) => x.fmt(f),
        }
    }
}
impl ::std::convert::From<i64> for WaitBarrierTargetTarget {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///`WaitBarrierTargetType`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum WaitBarrierTargetType {
    #[serde(rename = "session")]
    Session,
    #[serde(rename = "pid")]
    Pid,
}
impl ::std::fmt::Display for WaitBarrierTargetType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Session => f.write_str("session"),
            Self::Pid => f.write_str("pid"),
        }
    }
}
impl ::std::str::FromStr for WaitBarrierTargetType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "session" => Ok(Self::Session),
            "pid" => Ok(Self::Pid),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WaitBarrierTargetType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WaitBarrierTargetType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`WaitBarrierUntil`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WaitBarrierUntil {
    #[serde(default)]
    pub reason: ::std::string::String,
    #[serde(rename = "type")]
    pub type_: WaitBarrierUntilType,
    pub until_at: f64,
}
///`WaitBarrierUntilType`
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
pub enum WaitBarrierUntilType {
    #[serde(rename = "until")]
    Until,
}
impl ::std::fmt::Display for WaitBarrierUntilType {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Until => f.write_str("until"),
        }
    }
}
impl ::std::str::FromStr for WaitBarrierUntilType {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "until" => Ok(Self::Until),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for WaitBarrierUntilType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for WaitBarrierUntilType {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///`WakeControlParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct WakeControlParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///``methods_voice`` wake detector ``_on_detect``.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WakeDetectedPayload {
    pub phrase: ::std::string::String,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    pub start_new_session: bool,
}
///``pcm`` (or the ``pcm_b64`` alias): base64 int16 mono little-endian, 16 kHz only.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct WakeFeedParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pcm: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub pcm_b64: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub sample_rate: ::std::option::Option<i64>,
}
///`WakeFeedResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WakeFeedResult {
    pub fed: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
}
///``tools/wake_word.py::_describe_input_device`` — PortAudio diagnostics for the configured mic.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WakeInputDevice {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub default_samplerate: ::std::option::Option<f64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub error: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hostapi: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hostapi_index: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub max_input_channels: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    #[serde(default = "defaults::wake_input_device_selector")]
    pub selector: WakeInputDeviceSelector,
}
impl ::std::default::Default for WakeInputDevice {
    fn default() -> Self {
        Self {
            default_samplerate: Default::default(),
            error: Default::default(),
            hostapi: Default::default(),
            hostapi_index: Default::default(),
            max_input_channels: Default::default(),
            name: Default::default(),
            selector: defaults::wake_input_device_selector(),
        }
    }
}
///`WakeInputDeviceSelector`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum WakeInputDeviceSelector {
    Integer(i64),
    String(::std::string::String),
    Null,
}
impl ::std::default::Default for WakeInputDeviceSelector {
    fn default() -> Self {
        WakeInputDeviceSelector::Null
    }
}
impl ::std::convert::From<i64> for WakeInputDeviceSelector {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}
///`WakePauseResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WakePauseResult {
    pub paused: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
}
///`WakeResumeResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WakeResumeResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    pub resumed: bool,
}
/**``surface`` names the caller ("tui" | "gui"); ``persist`` is the explicit gesture that also
flips ``wake_word.enabled`` on; ``client_capture`` asks for PCM streamed via wake.feed.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct WakeStartParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub client_capture: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub persist: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session_id: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub surface: ::std::option::Option<::std::string::String>,
}
/**``started: false`` carries ``reason`` (unavailable / disabled / disabled_for_surface / owned);
``sample_rate`` / ``frame_length`` describe the PCM frames the armed detector expects.*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WakeStartResult {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub capture: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub enabled_persisted: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub frame_length: ::std::option::Option<i64>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub hint: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub owner_surface: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub phrase: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub provider: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub sample_rate: ::std::option::Option<i64>,
    pub started: bool,
}
///`WakeStatusParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct WakeStatusParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub client_capture: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub surface: ::std::option::Option<::std::string::String>,
}
/**``enabled`` is config truth; ``listening`` is this caller's armed detector; ``audio_silent``
means armed but deaf (see ``hint``).*/
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WakeStatusResult {
    pub audio_silent: bool,
    pub available: bool,
    pub capture: ::std::string::String,
    pub configured_surface: ::std::string::String,
    pub enabled: bool,
    pub frame_length: i64,
    pub hint: ::std::string::String,
    pub input_device: WakeInputDevice,
    pub listening: bool,
    pub local_input_available: bool,
    pub owned_by_caller: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub owner_surface: ::std::option::Option<::std::string::String>,
    pub phrase: ::std::string::String,
    pub provider: ::std::string::String,
    pub sample_rate: i64,
}
///`WakeStopParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
pub struct WakeStopParams {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub persist: ::std::option::Option<bool>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub profile: ::std::option::Option<::std::string::String>,
}
///`WakeStopResult`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WakeStopResult {
    pub disabled_persisted: bool,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub reason: ::std::option::Option<::std::string::String>,
    pub stopped: bool,
}
///A ``worker_executions`` row without its adoption digest.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkerExecution {
    pub execution_id: ::std::string::String,
    pub generation: i64,
    pub kind: ::std::string::String,
    pub last_sequence: i64,
    pub owner_epoch: i64,
    pub session_id: ::std::string::String,
    pub status: ::std::string::String,
}
///`WorkerPersistParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkerPersistParams {
    pub birth: f64,
    pub epoch: i64,
    pub execution_id: ::std::string::String,
    pub generation: i64,
    pub operation: ::std::string::String,
    pub payload: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    pub pid: i64,
    pub profile_id: ::std::string::String,
    pub secret: ::std::string::String,
    pub sequence: i64,
    pub session_id: ::std::string::String,
}
///The operation's durable receipt (``message_id`` for an append, delegation results, …).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct WorkerPersistResult(
    pub ::serde_json::Map<::std::string::String, ::serde_json::Value>,
);
impl ::std::ops::Deref for WorkerPersistResult {
    type Target = ::serde_json::Map<::std::string::String, ::serde_json::Value>;
    fn deref(&self) -> &::serde_json::Map<::std::string::String, ::serde_json::Value> {
        &self.0
    }
}
impl ::std::convert::From<WorkerPersistResult>
for ::serde_json::Map<::std::string::String, ::serde_json::Value> {
    fn from(value: WorkerPersistResult) -> Self {
        value.0
    }
}
impl ::std::convert::From<::serde_json::Map<::std::string::String, ::serde_json::Value>>
for WorkerPersistResult {
    fn from(
        value: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ) -> Self {
        Self(value)
    }
}
///`WorkerRegisterParams`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkerRegisterParams {
    pub birth: f64,
    pub execution_id: ::std::string::String,
    pub generation: i64,
    pub kind: ::std::string::String,
    pub pid: i64,
    pub profile_id: ::std::string::String,
    pub secret: ::std::string::String,
    pub session_id: ::std::string::String,
}
///The producer claim every worker verb proves (``gateway/session_worker.py::_SCOPE``).
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WorkerScopeParams {
    pub birth: f64,
    pub execution_id: ::std::string::String,
    pub generation: i64,
    pub pid: i64,
    pub profile_id: ::std::string::String,
    pub secret: ::std::string::String,
    pub session_id: ::std::string::String,
}
/// Generation of default values for serde.
pub mod defaults {
    pub(super) fn default_bool<const V: bool>() -> bool {
        V
    }
    pub(super) fn default_u64<T, const V: u64>() -> T
    where
        T: ::std::convert::TryFrom<u64>,
        <T as ::std::convert::TryFrom<u64>>::Error: ::std::fmt::Debug,
    {
        T::try_from(V).unwrap()
    }
    pub(super) fn billing_auto_reload_params_threshold() -> super::BillingAutoReloadParamsThreshold {
        super::BillingAutoReloadParamsThreshold::Null
    }
    pub(super) fn billing_auto_reload_params_top_up_amount() -> super::BillingAutoReloadParamsTopUpAmount {
        super::BillingAutoReloadParamsTopUpAmount::Null
    }
    pub(super) fn billing_charge_params_amount_usd() -> super::BillingChargeParamsAmountUsd {
        super::BillingChargeParamsAmountUsd::Null
    }
    pub(super) fn billing_charge_result_retry_after() -> super::BillingChargeResultRetryAfter {
        super::BillingChargeResultRetryAfter::Null
    }
    pub(super) fn billing_charge_status_result_amount_usd() -> super::BillingChargeStatusResultAmountUsd {
        super::BillingChargeStatusResultAmountUsd::Null
    }
    pub(super) fn billing_charge_status_result_retry_after() -> super::BillingChargeStatusResultRetryAfter {
        super::BillingChargeStatusResultRetryAfter::Null
    }
    pub(super) fn billing_mutation_result_retry_after() -> super::BillingMutationResultRetryAfter {
        super::BillingMutationResultRetryAfter::Null
    }
    pub(super) fn billing_pending_change_result_retry_after() -> super::BillingPendingChangeResultRetryAfter {
        super::BillingPendingChangeResultRetryAfter::Null
    }
    pub(super) fn billing_step_up_result_retry_after() -> super::BillingStepUpResultRetryAfter {
        super::BillingStepUpResultRetryAfter::Null
    }
    pub(super) fn browser_manage_params_action() -> super::BrowserAction {
        super::BrowserAction::Status
    }
    pub(super) fn canonical_config_set_params_value() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn canonical_create_params_max_turns() -> super::CanonicalCreateParamsMaxTurns {
        super::CanonicalCreateParamsMaxTurns::Null
    }
    pub(super) fn canonical_create_params_source() -> super::CanonicalCreateParamsSource {
        super::CanonicalCreateParamsSource::Cli
    }
    pub(super) fn canonical_groups_peer_invite_params_ttl_seconds() -> f64 {
        3600_f64
    }
    pub(super) fn canonical_list_params_scope() -> super::CanonicalListParamsScope {
        super::CanonicalListParamsScope::Live
    }
    pub(super) fn canonical_session_info_update_behind() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn canonical_snapshot_info_update_behind() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn clarify_lock_params_answer() -> ::serde_json::Value {
        ::serde_json::Value::String("".to_string())
    }
    pub(super) fn config_set_params_value() -> ::serde_json::Value {
        ::serde_json::Value::String("".to_string())
    }
    pub(super) fn config_set_result_value() -> super::ConfigSetResultValue {
        super::ConfigSetResultValue::Null
    }
    pub(super) fn cron_job_row_monitor_state() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn cron_job_row_repeat() -> super::CronJobRowRepeat {
        super::CronJobRowRepeat::Null
    }
    pub(super) fn cron_job_row_schedule() -> ::std::string::String {
        "?".to_string()
    }
    pub(super) fn cron_manage_params_action() -> super::CronAction {
        super::CronAction::List
    }
    pub(super) fn cron_manage_params_continuity() -> super::CronManageParamsContinuity {
        super::CronManageParamsContinuity::Null
    }
    pub(super) fn cron_manage_params_include_disabled() -> super::CronManageParamsIncludeDisabled {
        super::CronManageParamsIncludeDisabled::Null
    }
    pub(super) fn cron_manage_params_repeat() -> super::CronManageParamsRepeat {
        super::CronManageParamsRepeat::Null
    }
    pub(super) fn cron_manage_result_guidance() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn cron_manage_result_repeat() -> super::CronManageResultRepeat {
        super::CronManageResultRepeat::Null
    }
    pub(super) fn display_lease_viewer_id() -> () {
        ()
    }
    pub(super) fn display_observe_result_placement() -> ::std::string::String {
        "gateway".to_string()
    }
    pub(super) fn display_status_placement() -> ::std::string::String {
        "gateway".to_string()
    }
    pub(super) fn display_status_payload_placement() -> ::std::string::String {
        "gateway".to_string()
    }
    pub(super) fn display_stop_result_placement() -> ::std::string::String {
        "gateway".to_string()
    }
    pub(super) fn display_switch_sandbox_image_result_placement() -> ::std::string::String {
        "gateway".to_string()
    }
    pub(super) fn free_tier_claim_nudge_params_kind() -> super::FreeTierClaimNudgeParamsKind {
        super::FreeTierClaimNudgeParamsKind::Trial
    }
    pub(super) fn i18n_catalog_params_surface() -> super::LocaleSurface {
        super::LocaleSurface::Core
    }
    pub(super) fn image_generate_params_probe() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn image_render_params_terminal() -> super::ImageRenderParamsTerminal {
        super::ImageRenderParamsTerminal::Unicode
    }
    pub(super) fn mcp_server_entry_transport() -> ::std::string::String {
        "stdio".to_string()
    }
    pub(super) fn mcp_server_summary_tools() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn message_complete_payload_text() -> ::serde_json::Value {
        ::serde_json::Value::String("".to_string())
    }
    pub(super) fn nous_usage_dollars_status() -> ::std::string::String {
        "free".to_string()
    }
    pub(super) fn onboarding_start_params_facts_source() -> super::OnboardingFactsSource {
        super::OnboardingFactsSource::Local
    }
    pub(super) fn pet_cells_params_terminal() -> super::PetCellsParamsTerminal {
        super::PetCellsParamsTerminal::Unicode
    }
    pub(super) fn pet_cells_result_frames() -> super::PetCellsResultFrames {
        super::PetCellsResultFrames::Variant2
    }
    pub(super) fn pet_scale_params_scale() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn plan_usage_gauge_scope() -> ::std::string::String {
        "all".to_string()
    }
    pub(super) fn plugin_catalog_lookup_entry_tier() -> ::std::string::String {
        "community".to_string()
    }
    pub(super) fn plugin_setting_field_default() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn plugin_setting_field_value() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn plugins_manage_params_action() -> super::PluginsAction {
        super::PluginsAction::List
    }
    pub(super) fn process_entry_status() -> ::std::string::String {
        "running".to_string()
    }
    pub(super) fn profile_canonical_session_last_active() -> super::ProfileCanonicalSessionLastActive {
        super::ProfileCanonicalSessionLastActive::Number(0_f64)
    }
    pub(super) fn profile_canonical_session_started_at() -> super::ProfileCanonicalSessionStartedAt {
        super::ProfileCanonicalSessionStartedAt::Number(0_f64)
    }
    pub(super) fn profile_mirrored_auth() -> super::ProfileMirroredAuth {
        super::ProfileMirroredAuth::Boolean(false)
    }
    pub(super) fn profile_session_preview_last_active() -> super::ProfileSessionPreviewLastActive {
        super::ProfileSessionPreviewLastActive::Number(0_f64)
    }
    pub(super) fn profile_session_preview_started_at() -> super::ProfileSessionPreviewStartedAt {
        super::ProfileSessionPreviewStartedAt::Number(0_f64)
    }
    pub(super) fn profile_worker_session_last_active() -> super::ProfileWorkerSessionLastActive {
        super::ProfileWorkerSessionLastActive::Number(0_f64)
    }
    pub(super) fn profiles_configure_params_confirm_expensive_model() -> super::ProfilesConfigureParamsConfirmExpensiveModel {
        super::ProfilesConfigureParamsConfirmExpensiveModel::Null
    }
    pub(super) fn profiles_create_params_clone_all() -> super::ProfilesCreateParamsCloneAll {
        super::ProfilesCreateParamsCloneAll::Null
    }
    pub(super) fn profiles_create_params_clone_channels() -> super::ProfilesCreateParamsCloneChannels {
        super::ProfilesCreateParamsCloneChannels::Null
    }
    pub(super) fn profiles_create_params_clone_config() -> super::ProfilesCreateParamsCloneConfig {
        super::ProfilesCreateParamsCloneConfig::Null
    }
    pub(super) fn profiles_create_params_mirror_credentials() -> super::ProfilesCreateParamsMirrorCredentials {
        super::ProfilesCreateParamsMirrorCredentials::Null
    }
    pub(super) fn profiles_create_params_no_alias() -> super::ProfilesCreateParamsNoAlias {
        super::ProfilesCreateParamsNoAlias::Null
    }
    pub(super) fn profiles_create_params_no_skills() -> super::ProfilesCreateParamsNoSkills {
        super::ProfilesCreateParamsNoSkills::Null
    }
    pub(super) fn profiles_create_params_report() -> super::ProfilesCreateParamsReport {
        super::ProfilesCreateParamsReport::Null
    }
    pub(super) fn profiles_create_params_share_auth() -> super::ProfilesCreateParamsShareAuth {
        super::ProfilesCreateParamsShareAuth::Null
    }
    pub(super) fn profiles_create_params_sync_imports() -> super::ProfilesCreateParamsSyncImports {
        super::ProfilesCreateParamsSyncImports::Null
    }
    pub(super) fn profiles_list_params_include_sessions() -> super::ProfilesListParamsIncludeSessions {
        super::ProfilesListParamsIncludeSessions::Null
    }
    pub(super) fn profiles_set_asset_params_clear() -> super::ProfilesSetAssetParamsClear {
        super::ProfilesSetAssetParamsClear::Null
    }
    pub(super) fn prompt_receipt_result_result() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn prompt_submit_params_text() -> ::serde_json::Value {
        ::serde_json::Value::String("".to_string())
    }
    pub(super) fn provider_usage_window_scope() -> super::ProviderUsageWindowScope {
        super::ProviderUsageWindowScope::Account
    }
    pub(super) fn reload_mcp_result_host_ack() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn rollback_restore_result_debug() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn room_context_routing() -> super::RoomContextRouting {
        super::RoomContextRouting::Everyone
    }
    pub(super) fn session_automation_result_value() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn session_cwd_set_result_approval_mode() -> ::std::string::String {
        "manual".to_string()
    }
    pub(super) fn session_cwd_set_result_desktop_contract() -> super::SessionCwdSetResultDesktopContract {
        super::SessionCwdSetResultDesktopContract::Null
    }
    pub(super) fn session_cwd_set_result_update_behind() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn session_export_params_format() -> ::std::string::String {
        "json".to_string()
    }
    pub(super) fn session_live_info_approval_mode() -> ::std::string::String {
        "manual".to_string()
    }
    pub(super) fn session_live_info_desktop_contract() -> super::SessionLiveInfoDesktopContract {
        super::SessionLiveInfoDesktopContract::Null
    }
    pub(super) fn session_live_info_update_behind() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn setup_beat_result_answer() -> super::SetupBeatResultAnswer {
        super::SetupBeatResultAnswer::Null
    }
    pub(super) fn skill_catalog_entry_origin() -> ::std::string::String {
        "local".to_string()
    }
    pub(super) fn skills_manage_params_action() -> super::SkillsAction {
        super::SkillsAction::List
    }
    pub(super) fn stored_transcript_params_order() -> super::StoredTranscriptParamsOrder {
        super::StoredTranscriptParamsOrder::Oldest
    }
    pub(super) fn stored_transcript_row_content() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn stored_transcript_row_display_metadata() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn subscription_preview_result_retry_after() -> super::SubscriptionPreviewResultRetryAfter {
        super::SubscriptionPreviewResultRetryAfter::Null
    }
    pub(super) fn subscription_upgrade_result_retry_after() -> super::SubscriptionUpgradeResultRetryAfter {
        super::SubscriptionUpgradeResultRetryAfter::Null
    }
    pub(super) fn system_battery_result_category() -> super::BatteryCategory {
        super::BatteryCategory::Dim
    }
    pub(super) fn tool_complete_payload_result() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn transcript_message_content() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn transcript_message_display_metadata() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn ui_meta_conflict_expected() -> ::serde_json::Value {
        ::serde_json::Value::Null
    }
    pub(super) fn usage_limit_suggestion_provider() -> ::std::string::String {
        "nous".to_string()
    }
    pub(super) fn voice_record_params_action() -> super::VoiceRecordAction {
        super::VoiceRecordAction::Start
    }
    pub(super) fn voice_toggle_params_action() -> super::VoiceToggleAction {
        super::VoiceToggleAction::Status
    }
    pub(super) fn wake_input_device_selector() -> super::WakeInputDeviceSelector {
        super::WakeInputDeviceSelector::Null
    }
}
/// Error types.
pub mod error {
    /// Error from a `TryFrom` or `FromStr` implementation.
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
