//! Repo automation. `cargo xtask codegen [--check]` regenerates `talaria-protocol` from the pinned contract.

use std::{fs, path::PathBuf, process::ExitCode};

use serde_json::{json, Value};
use typify::{TypeSpace, TypeSpaceSettings};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// `anyOf: [..., {}]` accepts any JSON value, so it is exactly `{}`. typify cannot flatten the mix.
fn collapse_any(v: &mut Value) {
    match v {
        Value::Object(m) => {
            let has_empty = m.get("anyOf").and_then(Value::as_array).is_some_and(|a| {
                a.iter()
                    .any(|x| x.as_object().is_some_and(|o| o.is_empty()))
            });
            if has_empty {
                m.remove("anyOf");
            }
            m.values_mut().for_each(collapse_any);
        }
        Value::Array(a) => a.iter_mut().for_each(collapse_any),
        _ => {}
    }
}

/// Pydantic stamps every inline schema with a `title`; typify names types from it, so unrelated
/// enums titled "Kind" collide. Drop string titles so names derive from parent + property instead.
fn strip_titles(v: &mut Value) {
    match v {
        Value::Object(m) => {
            if m.get("title").is_some_and(Value::is_string) {
                m.remove("title");
            }
            m.values_mut().for_each(strip_titles);
        }
        Value::Array(a) => a.iter_mut().for_each(strip_titles),
        _ => {}
    }
}

/// Structs we send can only carry declared fields, so `additionalProperties: false` adds nothing
/// there; on structs we receive it would reject newer Hermes versions that add fields.
fn open_objects(v: &mut Value) {
    match v {
        Value::Object(m) => {
            if m.contains_key("properties")
                && m.get("additionalProperties") == Some(&Value::Bool(false))
            {
                m.remove("additionalProperties");
            }
            m.values_mut().for_each(open_objects);
        }
        Value::Array(a) => a.iter_mut().for_each(open_objects),
        _ => {}
    }
}

/// Rewrites `#/components/schemas/X` refs to `#/$defs/X` so typify sees one root document.
fn rewrite_refs(v: &mut Value) {
    match v {
        Value::Object(m) => {
            for (k, val) in m.iter_mut() {
                if k == "$ref" {
                    if let Value::String(s) = val {
                        *s = s.replace("#/components/schemas/", "#/$defs/");
                    }
                } else {
                    rewrite_refs(val);
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(rewrite_refs),
        _ => {}
    }
}

fn collect_refs(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            for (k, val) in m {
                if k == "$ref" {
                    if let Value::String(s) = val {
                        out.push(s.rsplit('/').next().unwrap().to_string());
                    }
                } else {
                    collect_refs(val, out);
                }
            }
        }
        Value::Array(a) => a.iter().for_each(|x| collect_refs(x, out)),
        _ => {}
    }
}

fn closure(defs: &serde_json::Map<String, Value>, name: &str) -> serde_json::Map<String, Value> {
    let mut seen = serde_json::Map::new();
    let mut stack = vec![name.to_string()];
    while let Some(n) = stack.pop() {
        if seen.contains_key(&n) {
            continue;
        }
        if let Some(d) = defs.get(&n) {
            seen.insert(n.clone(), d.clone());
            collect_refs(d, &mut stack);
        }
    }
    seen
}

fn probe(contract: &Value) {
    let mut defs = contract["components"]["schemas"].clone();
    rewrite_refs(&mut defs);
    collapse_any(&mut defs);
    strip_titles(&mut defs);
    open_objects(&mut defs);
    let defs = defs.as_object().unwrap();
    for name in defs.keys() {
        let sub = Value::Object(closure(defs, name));
        let one = json!({ "$schema": "http://json-schema.org/draft-07/schema#", "$defs": sub });
        let schema: schemars::schema::RootSchema = serde_json::from_value(one).unwrap();
        let mut ts = TypeSpace::new(&TypeSpaceSettings::default());
        let r = ts
            .add_root_schema(schema)
            .map_err(|e| e.to_string())
            .and_then(|_| ts.to_stream().map_err(|e| e.to_string()));
        if let Err(e) = r {
            println!("FAIL {name}: {e}");
        }
    }
}

/// typify marks a `default: false` bool `#[serde(default)]` but still serializes it. The schema default is
/// false, so omitting it is equivalent and keeps requests minimal (the gateway refuses unknown keys, and
/// a flag it never needed to see is a flag it cannot misread).
fn skip_default_false(src: &str) -> String {
    let lines: Vec<&str> = src.lines().collect();
    let mut out = Vec::with_capacity(lines.len());
    let mut i = 0;
    while i < lines.len() {
        let is_flag = lines[i].trim() == "#[serde(default)]"
            && lines.get(i + 1).is_some_and(|n| {
                n.trim_start().starts_with("pub ") && n.trim_end().ends_with(": bool,")
            });
        if is_flag {
            let indent = &lines[i][..lines[i].len() - lines[i].trim_start().len()];
            out.push(format!(
                "{indent}#[serde(default, skip_serializing_if = \"::std::ops::Not::not\")]"
            ));
        } else {
            out.push(lines[i].to_string());
        }
        i += 1;
    }
    out.join("\n") + "\n"
}

fn types_source(contract: &Value) -> Result<String, String> {
    let mut defs = contract["components"]["schemas"].clone();
    rewrite_refs(&mut defs);
    collapse_any(&mut defs);
    strip_titles(&mut defs);
    open_objects(&mut defs);
    let root = json!({ "$schema": "http://json-schema.org/draft-07/schema#", "$defs": defs });
    let schema: schemars::schema::RootSchema =
        serde_json::from_value(root).map_err(|e| format!("root schema: {e}"))?;
    let mut ts = TypeSpace::new(&TypeSpaceSettings::default());
    ts.add_root_schema(schema)
        .map(|_| ())
        .map_err(|e| format!("typify: {e}"))?;
    let file: syn::File = syn::parse2(ts.to_stream().map_err(|e| format!("stream: {e}"))?)
        .map_err(|e| format!("parse: {e}"))?;
    Ok(skip_default_false(&prettyplease::unparse(&file)))
}

fn pascal(name: &str) -> String {
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(|p| {
            let mut cs = p.chars();
            cs.next()
                .map(|f| f.to_ascii_uppercase().to_string() + cs.as_str())
                .unwrap_or_default()
        })
        .collect()
}

/// Resolves a param/result schema to a path in `types`, failing on anything typify did not emit.
fn type_path(
    sch: &Value,
    known: &std::collections::HashSet<String>,
    ctx: &str,
) -> Result<String, String> {
    match sch.get("$ref").and_then(Value::as_str) {
        Some(r) => {
            let n = pascal(r.rsplit('/').next().unwrap());
            if known.contains(&n) {
                Ok(format!("t::{n}"))
            } else {
                Err(format!("{ctx}: type {n} not generated"))
            }
        }
        None => Ok("::serde_json::Value".to_string()),
    }
}

fn methods_source(contract: &Value, types_src: &str) -> Result<String, String> {
    let known: std::collections::HashSet<String> = types_src
        .lines()
        .filter_map(|l| {
            l.strip_prefix("pub struct ")
                .or_else(|| l.strip_prefix("pub enum "))
                .or_else(|| l.strip_prefix("pub type "))
        })
        .map(|r| {
            r.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap()
                .to_string()
        })
        .collect();
    let list = |k: &str| contract[k].as_array().cloned().unwrap_or_default();
    // Canonical entries win over same-named legacy methods: their params and results differ.
    let mut methods: std::collections::BTreeMap<String, (bool, Value)> =
        std::collections::BTreeMap::new();
    for m in list("methods") {
        methods.insert(m["name"].as_str().unwrap().into(), (false, m));
    }
    for m in list("x-canonical-methods") {
        methods.insert(m["name"].as_str().unwrap().into(), (true, m));
    }

    let mut out = String::from("//! @generated by `cargo xtask codegen` from the pinned contract. Do not edit.\n\nuse super::types as t;\n\n");
    out += "/// A client-to-server method call.\npub trait Method {\n    const NAME: &'static str;\n    /// True when the method is in the `hermes-gateway-v1` canonical catalog.\n    const CANONICAL: bool;\n    /// True when the method's params have a `profile` field, so a connection can pin it.\n    const TAKES_PROFILE: bool;\n    type Params: ::serde::Serialize;\n    type Result: ::serde::de::DeserializeOwned;\n}\n\n";
    let mut seen = std::collections::HashSet::new();
    for (name, (canonical, m)) in &methods {
        let id = pascal(name);
        if !seen.insert(id.clone()) {
            return Err(format!("method name collision on {id}"));
        }
        let params = type_path(&m["params"][0]["schema"], &known, name)?;
        let result = type_path(&m["result"]["schema"], &known, name)?;
        let takes_profile = m["params"][0]["schema"]["$ref"]
            .as_str()
            .and_then(|r| r.rsplit('/').next())
            .is_some_and(|n| {
                contract["components"]["schemas"][n]["properties"]["profile"].is_object()
            });
        out += &format!("pub struct {id};\nimpl Method for {id} {{\n    const NAME: &'static str = {name:?};\n    const CANONICAL: bool = {canonical};\n    const TAKES_PROFILE: bool = {takes_profile};\n    type Params = {params};\n    type Result = {result};\n}}\n");
    }
    out += "\n/// A server-to-client request; the client must answer each one exactly once, by id.\npub trait ServerRequest {\n    const NAME: &'static str;\n    type Params: ::serde::de::DeserializeOwned;\n    type Result: ::serde::Serialize;\n}\n\n";
    let mut names = Vec::new();
    for m in list("x-server-requests") {
        let name = m["name"].as_str().unwrap();
        let id = format!("Srq{}", pascal(name));
        let params = type_path(&m["params"][0]["schema"], &known, name)?;
        let result = type_path(&m["result"]["schema"], &known, name)?;
        out += &format!("pub struct {id};\nimpl ServerRequest for {id} {{\n    const NAME: &'static str = {name:?};\n    type Params = {params};\n    type Result = {result};\n}}\n");
        names.push(name.to_string());
    }
    out += &format!("pub const SERVER_REQUESTS: &[&str] = &{names:?};\n\n");
    out += "/// A server-to-client event, carried as `{\"method\":\"event\",\"params\":{\"type\":NAME,\"payload\":..}}`.\npub trait Event {\n    const NAME: &'static str;\n    type Payload: ::serde::de::DeserializeOwned;\n}\n\n";
    let mut evs = Vec::new();
    for m in list("x-notifications") {
        let name = m["name"].as_str().unwrap();
        let id = format!("Ev{}", pascal(name));
        let payload = type_path(&m["params"][0]["schema"], &known, name)?;
        out += &format!("pub struct {id};\nimpl Event for {id} {{\n    const NAME: &'static str = {name:?};\n    type Payload = {payload};\n}}\n");
        evs.push(name.to_string());
    }
    out += &format!("pub const EVENTS: &[&str] = &{evs:?};\n");
    let file: syn::File = syn::parse_str(&out).map_err(|e| format!("methods parse: {e}"))?;
    Ok(prettyplease::unparse(&file))
}

/// `cargo xtask bundle [--debug] [--sign] [--notarize]`: builds Talaria.app under target/bundle.
///
/// Without `--sign` it is ad-hoc signed. `--sign` signs it with the Developer ID Application
/// certificate in the login keychain (or `TALARIA_SIGN_IDENTITY`), with the hardened runtime and a
/// secure timestamp. `--notarize` also sends it to Apple with the notarytool keychain profile
/// `talaria-notary` (or `TALARIA_NOTARY_PROFILE`), staples the ticket, checks Gatekeeper accepts it
/// and writes `Talaria-<version>.zip` beside it. Signing material never leaves the keychain, and the
/// identity's name (which holds the developer's legal name) is never printed.
fn bundle(debug: bool, sign: bool, notarize: bool) -> Result<PathBuf, String> {
    use std::process::Command;
    let sign = sign || notarize;
    if sign && debug {
        return Err("sign a release build: leave out --debug".into());
    }
    let identity = if sign {
        Some(signing_identity()?)
    } else {
        None
    };
    let profile = if debug { "debug" } else { "release" };
    let mut build = Command::new("cargo");
    build
        .args(["build", "-p", "talaria-app", "-p", "talaria-status"])
        .current_dir(root());
    if !debug {
        build.arg("--release");
    }
    if !build.status().map_err(|e| e.to_string())?.success() {
        return Err("cargo build failed".into());
    }
    let dir = root().join("target/bundle");
    let app = dir.join("Talaria.app");
    let _ = fs::remove_dir_all(&app);
    let macos = app.join("Contents/MacOS");
    fs::create_dir_all(&macos).map_err(|e| e.to_string())?;
    fs::copy(
        root().join(format!("target/{profile}/talaria")),
        macos.join("Talaria"),
    )
    .map_err(|e| e.to_string())?;
    // What Claude Code's hooks run (ADR 0017).
    fs::copy(
        root().join(format!("target/{profile}/talaria-hook")),
        macos.join("talaria-hook"),
    )
    .map_err(|e| e.to_string())?;
    // What puts Talaria on the user's tailnet for their phone (ADR 0019). It needs Go: a build without
    // it works, and Settings → Phone says what is missing. A release always has it.
    let link = macos.join("talaria-link");
    let built = Command::new(root().join("phone/link/build.sh"))
        .arg("helper")
        .status()
        .is_ok_and(|s| s.success());
    if built {
        fs::copy(root().join("phone/link/build/talaria-link"), &link).map_err(|e| e.to_string())?;
    } else if sign {
        return Err("building phone/link failed (it needs Go): a release includes it".into());
    } else {
        eprintln!("Built without phone support: phone/link needs Go (brew install go).");
    }
    // The microphone and the speaker for talking with agents (ADR 0023). It needs Xcode's macOS 26 SDK: a
    // build without it works, and Settings → Voice says what is missing. A release always has it.
    let voice = macos.join("talaria-voice");
    let has_voice = Command::new(root().join("voice/build.sh"))
        .status()
        .is_ok_and(|s| s.success());
    if has_voice {
        fs::copy(root().join("voice/build/talaria-voice"), &voice).map_err(|e| e.to_string())?;
    } else if sign {
        return Err(
            "building voice failed (it needs the macOS 26 SDK): a release includes it".into(),
        );
    } else {
        eprintln!("Built without voice: voice/build.sh needs Xcode with the macOS 26 SDK.");
    }
    let resources = app.join("Contents/Resources");
    fs::create_dir_all(&resources).map_err(|e| e.to_string())?;
    fs::copy(
        root().join("xtask/resources/AppIcon.icns"),
        resources.join("AppIcon.icns"),
    )
    .map_err(|e| e.to_string())?;
    let version = bundle_version();
    let build = Version::parse(&version)?.build();
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Talaria</string>
  <key>CFBundleDisplayName</key><string>Talaria</string>
  <key>CFBundleIdentifier</key><string>dev.trimeego.talaria</string>
  <key>CFBundleExecutable</key><string>Talaria</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundleShortVersionString</key><string>{version}</string>
  <key>CFBundleVersion</key><string>{build}</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>SUFeedURL</key><string>https://github.com/Trimeego/talaria/releases/latest/download/appcast.xml</string>
  <key>SUPublicEDKey</key><string>Q4nExRfhl4eKUEAbmXL2vqMviRPi0Sb8n/kHhsePehE=</string>
  <key>NSPrincipalClass</key><string>NSApplication</string>
  <key>NSAppleEventsUsageDescription</key><string>A program in a Talaria terminal wants to control another app.</string>
  <key>NSSpeechRecognitionUsageDescription</key><string>Talaria turns what you say into text on this Mac, if you turn voice on.</string>
  <key>NSMicrophoneUsageDescription</key><string>Talaria listens while you hold the talk keys, if you turn voice on. A program in a Talaria terminal may also use the microphone.</string>
  <key>NSLocalNetworkUsageDescription</key><string>Talaria reaches your phone directly, and shows faces on your ESP Buddy, if you add them. A program in a Talaria terminal may also use your local network.</string>
  <key>NSDesktopFolderUsageDescription</key><string>A program in a Talaria terminal wants to use your Desktop folder.</string>
  <key>NSDocumentsFolderUsageDescription</key><string>A program in a Talaria terminal wants to use your Documents folder.</string>
  <key>NSDownloadsFolderUsageDescription</key><string>A program in a Talaria terminal wants to use your Downloads folder.</string>
  <key>NSRemovableVolumesUsageDescription</key><string>A program in a Talaria terminal wants to use a removable drive.</string>
  <key>NSNetworkVolumesUsageDescription</key><string>A program in a Talaria terminal wants to use a network drive.</string>
</dict>
</plist>
"#
    );
    fs::write(app.join("Contents/Info.plist"), plist).map_err(|e| e.to_string())?;
    let sparkle = embed_sparkle(&app)?;
    // Inside out, without --deep: Sparkle's helpers, the framework, then the app. Only the app
    // takes Talaria's entitlements; the voice helper takes its own, the microphone.
    let mut parts = vec![
        sparkle.join("Versions/B/Autoupdate"),
        sparkle.join("Versions/B/Updater.app"),
        sparkle.clone(),
        macos.join("talaria-hook"),
    ];
    parts.extend(built.then_some(link));
    parts.extend(has_voice.then_some(voice.clone()));
    for part in parts {
        let mut cs = Command::new("codesign");
        cs.arg("--force");
        match &identity {
            Some(id) => cs.args(["--options", "runtime", "--timestamp", "--sign", id]),
            None => cs.args(["--sign", "-"]),
        };
        if part == voice {
            cs.arg("--entitlements")
                .arg(root().join("voice/talaria-voice.entitlements"));
        }
        let out = cs.arg(&part).output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!(
                "codesign {} failed: {}",
                part.display(),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
    }
    let mut codesign = Command::new("codesign");
    codesign.arg("--force");
    match &identity {
        Some(id) => {
            let entitlements = root().join("xtask/resources/Talaria.entitlements");
            codesign
                .args(["--options", "runtime", "--timestamp", "--entitlements"])
                .arg(entitlements)
                .args(["--sign", id]);
            eprintln!("Signing with the Developer ID certificate (macOS may ask to allow codesign to use its key: choose Always Allow)…");
        }
        None => {
            codesign.args(["--sign", "-"]);
        }
    }
    if !codesign
        .arg(&app)
        .status()
        .map_err(|e| e.to_string())?
        .success()
    {
        return Err("codesign failed".into());
    }
    let size = fs::metadata(macos.join("Talaria"))
        .map_err(|e| e.to_string())?
        .len();
    eprintln!("Talaria.app: {:.1} MB", size as f64 / 1e6);
    if identity.is_some() {
        run(Command::new("codesign")
            .args(["--verify", "--strict", "--verbose=2"])
            .arg(&app))?;
    }
    if notarize {
        let profile =
            std::env::var("TALARIA_NOTARY_PROFILE").unwrap_or_else(|_| "talaria-notary".into());
        let upload = dir.join("Talaria-notarize.zip");
        let _ = fs::remove_file(&upload);
        run(Command::new("ditto")
            .args(["-c", "-k", "--keepParent"])
            .arg(&app)
            .arg(&upload))?;
        eprintln!("Sending to Apple's notary service (usually a few minutes)…");
        let out = Command::new("xcrun")
            .args([
                "notarytool",
                "submit",
                "--keychain-profile",
                &profile,
                "--wait",
                "--output-format",
                "json",
            ])
            .arg(&upload)
            .output()
            .map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&upload);
        let reply: Value = serde_json::from_slice(&out.stdout).unwrap_or(Value::Null);
        let status = reply["status"].as_str().unwrap_or("");
        if status != "Accepted" {
            if let Some(id) = reply["id"].as_str() {
                let _ = Command::new("xcrun")
                    .args(["notarytool", "log", id, "--keychain-profile", &profile])
                    .status();
            }
            let why = String::from_utf8_lossy(&out.stderr);
            return Err(format!(
                "notarization was not accepted ({status:?}): {}",
                why.trim()
            ));
        }
        run(Command::new("xcrun")
            .args(["stapler", "staple", "-q"])
            .arg(&app))?;
        run(Command::new("spctl")
            .args(["--assess", "--type", "execute", "--verbose=2"])
            .arg(&app))?;
        let zip = dir.join(format!("Talaria-{version}.zip"));
        let _ = fs::remove_file(&zip);
        run(Command::new("ditto")
            .args(["-c", "-k", "--keepParent"])
            .arg(&app)
            .arg(&zip))?;
        eprintln!("Notarized and stapled: {}", zip.display());
    }
    Ok(app)
}

/// The version stamped into the bundle: the workspace's, or `TALARIA_BUNDLE_VERSION` (for trying
/// an update between two local builds).
fn bundle_version() -> String {
    std::env::var("TALARIA_BUNDLE_VERSION")
        .ok()
        .filter(|v| Version::parse(v).is_ok())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned())
}

/// A release's version, `0.4.0` or `0.4.0-beta.1`. A beta comes before its release.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Version {
    numbers: Vec<u64>,
    beta: Option<u64>,
}

impl Version {
    fn parse(v: &str) -> Result<Self, String> {
        let bad = || format!("{v:?} is not a version: use 0.4.0, or 0.4.0-beta.1 for a beta");
        let number = |n: &str| match n.bytes().all(|b| b.is_ascii_digit()) {
            true => n.parse::<u64>().map_err(|_| bad()),
            false => Err(bad()),
        };
        let (numbers, beta) = match v.split_once("-beta.") {
            Some((n, b)) => (n, Some(number(b)?)),
            None => (v, None),
        };
        let numbers = numbers.split('.').map(number).collect::<Result<_, _>>()?;
        Ok(Version { numbers, beta })
    }

    /// What Sparkle compares (CFBundleVersion and `sparkle:version`): `0.4.0b1`. Sparkle ignores
    /// what follows a dash, so `0.4.0-beta.1`, `0.4.0-beta.2` and `0.4.0` would be one version.
    fn build(&self) -> String {
        let numbers: Vec<String> = self.numbers.iter().map(u64::to_string).collect();
        let beta = self.beta.map(|b| format!("b{b}")).unwrap_or_default();
        numbers.join(".") + &beta
    }

    fn order(&self) -> (&[u64], u64) {
        (&self.numbers, self.beta.unwrap_or(u64::MAX))
    }
}

/// The GitHub release that only holds the beta channel's feed, at an address that never changes
/// (the app's `updater::BETA_FEED`). A pre-release, so it is never the "latest" one.
const BETA_FEED_TAG: &str = "beta-feed";
const BETA_FEED: &str = "appcast-beta.xml";

const REPO: &str = "Trimeego/talaria";
/// Sparkle's key is kept under this keychain account (ADR 0008).
const SPARKLE_ACCOUNT: &str = "dev.trimeego.talaria";

/// `cargo xtask release [--publish] [--unsigned [--debug]] [--base-url <url>]`: a notarized
/// `Talaria-<version>.zip`, signed for Sparkle with the keychain's EdDSA key, and an
/// `appcast.xml` for it, both in target/bundle. `--publish` then creates the GitHub release
/// `v<version>` with both attached; the app's feed is the latest release's appcast. A version such
/// as `0.4.0-beta.1` is a beta: a GitHub pre-release, which is never the latest one, so only the
/// beta feed names it. Every release, beta or not, rewrites the beta feed. `--unsigned`
/// skips Developer ID signing and notarization (only for trying an update locally, never with
/// `--publish`); `--base-url` replaces the release's download URL in the appcast.
fn release(args: &[String]) -> Result<(), String> {
    use std::process::Command;
    let flag = |f: &str| args.iter().any(|a| a == f);
    let value = |f: &str| {
        args.iter()
            .position(|a| a == f)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let (publish, unsigned, debug) = (flag("--publish"), flag("--unsigned"), flag("--debug"));
    if publish && (unsigned || debug || value("--base-url").is_some()) {
        return Err("--publish takes a notarized release build only".into());
    }
    if debug && !unsigned {
        return Err("--debug needs --unsigned".into());
    }
    let version = bundle_version();
    let parsed = Version::parse(&version)?;
    let beta = parsed.beta.is_some();
    let tag = format!("v{version}");
    // Only a published release needs notes: a local try-out may carry any version.
    let notes = release_notes(&version, beta);
    if publish && notes.as_deref().unwrap_or_default().is_empty() {
        return Err(match beta {
            true => "CHANGELOG.md has nothing under \"Unreleased\" for this beta".into(),
            false => format!(
                "CHANGELOG.md has no section for {version}: rename \"Unreleased\" to \"{version} · <date>\""
            ),
        });
    }
    let mut commit = String::new();
    let mut beta_feed = None;
    if publish {
        let dirty = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(root())
            .output()
            .map_err(|e| e.to_string())?;
        if !dirty.stdout.is_empty() {
            return Err("commit or stash changes before publishing a release".into());
        }
        let exists = Command::new("gh")
            .args(["release", "view", &tag, "-R", REPO])
            .output()
            .map_err(|e| e.to_string())?;
        if exists.status.success() {
            return Err(format!(
                "release {tag} already exists: bump the workspace version"
            ));
        }
        commit = pushed_commit(beta)?;
        // Read before the build, so a feed that cannot be read stops the release early.
        beta_feed = published_beta_feed()?;
        check()?;
    }
    let app = bundle(debug, false, !unsigned)?;
    let dir = app.parent().unwrap().to_path_buf();
    let zip = dir.join(format!("Talaria-{version}.zip"));
    if unsigned {
        let _ = fs::remove_file(&zip);
        run(Command::new("ditto")
            .args(["-c", "-k", "--sequesterRsrc", "--keepParent"])
            .arg(&app)
            .arg(&zip))?;
    }
    let dist = sparkle_dist()?;
    eprintln!(
        "Signing the update with Sparkle's key (macOS may ask to allow sign_update to use it)…"
    );
    let out = Command::new(dist.join("bin/sign_update"))
        .args(["--account", SPARKLE_ACCOUNT])
        .arg(&zip)
        .output()
        .map_err(|e| e.to_string())?;
    let attrs = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if !out.status.success() || !attrs.starts_with("sparkle:edSignature=") {
        return Err(format!(
            "sign_update failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let date = Command::new("date")
        .args(["-u", "+%a, %d %b %Y %H:%M:%S +0000"])
        .env("LC_ALL", "C")
        .output()
        .map_err(|e| e.to_string())?;
    let date = String::from_utf8_lossy(&date.stdout).trim().to_owned();
    let base = value("--base-url")
        .unwrap_or_else(|| format!("https://github.com/{REPO}/releases/download/{tag}"));
    let channel = match beta {
        true => "\n      <sparkle:channel>beta</sparkle:channel>",
        false => "",
    };
    let build = parsed.build();
    let item = format!(
        r#"<item>
      <title>Talaria {version}</title>
      <link>https://github.com/{REPO}/releases/tag/{tag}</link>
      <pubDate>{date}</pubDate>{channel}
      <sparkle:version>{build}</sparkle:version>
      <sparkle:shortVersionString>{version}</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>13.0</sparkle:minimumSystemVersion>
      <enclosure url="{base}/Talaria-{version}.zip" {attrs} type="application/octet-stream"/>
    </item>"#
    );
    let beta_path = dir.join(BETA_FEED);
    fs::write(
        &beta_path,
        appcast(&beta_items(&item, beta_feed.as_deref().unwrap_or_default())),
    )
    .map_err(|e| e.to_string())?;
    let feed = dir.join("appcast.xml");
    // A beta never gets a stable feed, not even a local one.
    let _ = fs::remove_file(&feed);
    if !beta {
        fs::write(&feed, appcast(&[item])).map_err(|e| e.to_string())?;
        eprintln!("Appcast: {}", feed.display());
    }
    eprintln!(
        "Update: {}\nBeta appcast: {}",
        zip.display(),
        beta_path.display()
    );
    if publish {
        let mut gh = Command::new("gh");
        gh.args(["release", "create", &tag, "-R", REPO, "--title"])
            .arg(format!("Talaria {version}"))
            .args(["--target", &commit, "--notes"])
            .arg(notes.unwrap_or_default())
            .arg(&zip)
            .current_dir(root());
        if beta {
            gh.args(["--prerelease", "--latest=false"]);
        } else {
            // The README's download link: the same file under a name that never changes.
            let latest = dir.join("Talaria.zip");
            fs::copy(&zip, &latest).map_err(|e| e.to_string())?;
            gh.arg(&latest).arg(&feed);
        }
        run(&mut gh)?;
        publish_beta_feed(&beta_path).map_err(|e| {
            format!(
                "{tag} is published, but the beta feed is not ({e}). Finish with: \
                 gh release upload {BETA_FEED_TAG} -R {REPO} --clobber {}",
                beta_path.display()
            )
        })?;
        eprintln!("Published {tag}.");
    } else if !unsigned {
        eprintln!("Not published: run again with --publish to create the GitHub release {tag}.");
    }
    Ok(())
}

fn appcast(items: &[String]) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">
  <channel>
    <title>Talaria</title>
    <link>https://github.com/{REPO}/releases</link>
    {}
  </channel>
</rss>
"#,
        items.join("\n    ")
    )
}

/// The beta feed's items after `new` is released: the newest stable release and the newest beta,
/// from `new` and the feed published now. The stable one takes beta users on once it is out.
fn beta_items(new: &str, published: &str) -> Vec<String> {
    let version = |item: &str| {
        let (_, v) = item.split_once("<sparkle:shortVersionString>")?;
        Version::parse(v.split_once('<')?.0).ok()
    };
    let mut items: Vec<(Version, &str)> = published
        .split_inclusive("</item>")
        .filter_map(|part| Some(&part[part.find("<item>")?..]))
        .chain([new])
        .filter_map(|item| Some((version(item)?, item)))
        .collect();
    items.sort_by(|a, b| b.0.order().cmp(&a.0.order()));
    let newest = |beta: bool| items.iter().find(|(v, _)| v.beta.is_some() == beta);
    [newest(false), newest(true)]
        .into_iter()
        .flatten()
        .map(|(_, item)| (*item).to_owned())
        .collect()
}

/// The commit to tag: HEAD, once GitHub has it. A stable release comes from main; a beta may come
/// from any branch.
fn pushed_commit(beta: bool) -> Result<String, String> {
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(root())
            .output()
            .map_err(|e| e.to_string())?;
        match out.status.success() {
            true => Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned()),
            false => Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()),
        }
    };
    let on = git(&[
        "branch",
        "-r",
        "--contains",
        "HEAD",
        "--format=%(refname:short)",
    ])?;
    if !on.lines().any(|b| b == "origin/main" || beta) {
        return Err(match beta {
            true => "push this branch before publishing a beta from it".into(),
            false => {
                "a stable release comes from main: merge and push first (or use a -beta.N version)"
                    .into()
            }
        });
    }
    git(&["rev-parse", "HEAD"])
}

/// The beta feed as published now; None before the first release that writes it.
fn published_beta_feed() -> Result<Option<String>, String> {
    let gh = |args: &[&str]| {
        std::process::Command::new("gh")
            .args(["release", args[0], BETA_FEED_TAG, "-R", REPO])
            .args(&args[1..])
            .output()
            .map_err(|e| e.to_string())
    };
    let view = gh(&["view", "--json", "assets", "-q", ".assets[].name"])?;
    if !view.status.success() {
        let why = String::from_utf8_lossy(&view.stderr);
        return match why.contains("release not found") {
            true => Ok(None),
            false => Err(format!("could not look for the beta feed: {}", why.trim())),
        };
    }
    if !String::from_utf8_lossy(&view.stdout)
        .lines()
        .any(|n| n == BETA_FEED)
    {
        return Ok(None);
    }
    let out = gh(&["download", "-p", BETA_FEED, "-O", "-"])?;
    match out.status.success() {
        true => Ok(Some(String::from_utf8_lossy(&out.stdout).into_owned())),
        false => Err(format!(
            "could not read the beta feed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )),
    }
}

/// Puts the feed at its fixed address, making the release that holds it the first time.
fn publish_beta_feed(feed: &std::path::Path) -> Result<(), String> {
    use std::process::Command;
    let exists = Command::new("gh")
        .args(["release", "view", BETA_FEED_TAG, "-R", REPO])
        .output()
        .map_err(|e| e.to_string())?
        .status
        .success();
    if !exists {
        run(Command::new("gh").args([
            "release",
            "create",
            BETA_FEED_TAG,
            "-R",
            REPO,
            "--target",
            "main",
            "--prerelease",
            "--latest=false",
            "--title",
            "Beta update feed",
            "--notes",
            "Not a release: the list of updates for Talarias set to Beta in Settings → General.",
        ]))?;
    }
    run(Command::new("gh")
        .args(["release", "upload", BETA_FEED_TAG, "-R", REPO, "--clobber"])
        .arg(feed))
}

/// A version's section of `CHANGELOG.md`, without its heading and icon comments. A beta's notes are
/// "Unreleased": everything since the last stable release.
fn release_notes(version: &str, beta: bool) -> Option<String> {
    let text = fs::read_to_string(root().join("CHANGELOG.md")).ok()?;
    let heading = match beta {
        true => "\n## Unreleased".to_owned(),
        false => format!("\n## {version} · "),
    };
    let (_, rest) = text.split_once(&heading)?;
    let (_, body) = rest.split_once('\n')?;
    let body = body.split("\n## ").next().unwrap_or_default();
    let lines: Vec<&str> = body
        .lines()
        .map(|l| l.split(" <!--").next().unwrap_or(l))
        .collect();
    Some(lines.join("\n").trim().to_owned())
}

/// Sparkle 2, pinned by version and SHA-256 of its release tarball (ADR 0008).
const SPARKLE_VERSION: &str = "2.10.1";
const SPARKLE_SHA256: &str = "1a856d2a9edb8e628de88121d7be04cf0e2167f8641650b78fca00b14244cf27";

/// The unpacked Sparkle release under target/sparkle/<version>, downloaded and checked once.
fn sparkle_dist() -> Result<PathBuf, String> {
    use std::process::Command;
    let dir = root().join(format!("target/sparkle/{SPARKLE_VERSION}"));
    if dir.join("Sparkle.framework").is_dir() && dir.join("bin/sign_update").is_file() {
        return Ok(dir);
    }
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tarball = dir.with_extension("tar.xz");
    eprintln!("Downloading Sparkle {SPARKLE_VERSION}…");
    run(Command::new("curl")
        .args(["-sSLf", "--proto", "=https", "--proto-redir", "=https", "-o"])
        .arg(&tarball)
        .arg(format!(
            "https://github.com/sparkle-project/Sparkle/releases/download/{SPARKLE_VERSION}/Sparkle-{SPARKLE_VERSION}.tar.xz"
        )))?;
    let out = Command::new("shasum")
        .args(["-a", "256"])
        .arg(&tarball)
        .output()
        .map_err(|e| e.to_string())?;
    let sum = String::from_utf8_lossy(&out.stdout);
    if sum.split_whitespace().next() != Some(SPARKLE_SHA256) {
        let _ = fs::remove_file(&tarball);
        return Err("the Sparkle download does not match its pinned SHA-256".into());
    }
    run(Command::new("tar")
        .arg("-xf")
        .arg(&tarball)
        .arg("-C")
        .arg(&dir))?;
    let _ = fs::remove_file(&tarball);
    Ok(dir)
}

/// Copies Sparkle.framework into the app's Contents/Frameworks and returns its path. `ditto` keeps
/// the framework's symlinks (a plain copy breaks its signature). The XPC services are left out:
/// Talaria is not sandboxed, and Sparkle uses them only for sandboxed apps.
fn embed_sparkle(app: &std::path::Path) -> Result<PathBuf, String> {
    use std::process::Command;
    let dist = sparkle_dist()?;
    let frameworks = app.join("Contents/Frameworks");
    fs::create_dir_all(&frameworks).map_err(|e| e.to_string())?;
    let dest = frameworks.join("Sparkle.framework");
    run(Command::new("ditto")
        .arg(dist.join("Sparkle.framework"))
        .arg(&dest))?;
    fs::remove_dir_all(dest.join("Versions/B/XPCServices")).map_err(|e| e.to_string())?;
    fs::remove_file(dest.join("XPCServices")).map_err(|e| e.to_string())?;
    for dev in ["Headers", "PrivateHeaders", "Modules"] {
        let _ = fs::remove_dir_all(dest.join("Versions/B").join(dev));
        let _ = fs::remove_file(dest.join(dev));
    }
    Ok(dest)
}

/// Everything that must pass before a push to `main` or a release, run on this Mac: there is no
/// GitHub workflow. Stops at the first step that fails.
fn check() -> Result<(), String> {
    use std::process::Command;
    let steps: [(&str, &[&str]); 5] = [
        ("cargo", &["fmt", "--all", "--check"]),
        ("cargo", &["xtask", "codegen", "--check"]),
        (
            "cargo",
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        ),
        ("cargo", &["test", "--workspace"]),
        // What puts Talaria on the tailnet for a phone (ADR 0019).
        ("phone/link/build.sh", &["helper"]),
    ];
    for (program, args) in steps {
        let step = format!("{program} {}", args.join(" "));
        eprintln!("check: {step}");
        let mut cmd = match program {
            "cargo" => Command::new(program),
            script => Command::new(root().join(script)),
        };
        run(cmd.args(args).current_dir(root())).map_err(|e| format!("{step}: {e}"))?;
    }
    Ok(())
}

/// Runs a command, failing with its name when it fails.
fn run(cmd: &mut std::process::Command) -> Result<(), String> {
    let name = cmd.get_program().to_string_lossy().into_owned();
    match cmd.status() {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(format!("{name} failed ({s})")),
        Err(e) => Err(format!("{name}: {e}")),
    }
}

/// The Developer ID Application identity to sign with: `TALARIA_SIGN_IDENTITY`, or the one such
/// certificate in the login keychain. Its hash is returned, so the name is never shown.
fn signing_identity() -> Result<String, String> {
    if let Ok(id) = std::env::var("TALARIA_SIGN_IDENTITY") {
        if !id.trim().is_empty() {
            return Ok(id);
        }
    }
    let out = std::process::Command::new("security")
        .args(["find-identity", "-v", "-p", "codesigning"])
        .output()
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    let found: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("\"Developer ID Application:"))
        .filter_map(|l| l.split_whitespace().nth(1))
        .collect();
    match found.as_slice() {
        [one] => Ok((*one).to_owned()),
        [] => Err("no Developer ID Application certificate in the keychain (Xcode, Settings, Accounts, Manage Certificates, +)".into()),
        _ => Err("more than one Developer ID Application certificate: set TALARIA_SIGN_IDENTITY to the hash of the one to use".into()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("probe") => {
            let path = root().join("contracts/hermes-v0.23.5/gateway-contract.openrpc.json");
            probe(&serde_json::from_slice(&fs::read(&path).unwrap()).unwrap());
            ExitCode::SUCCESS
        }
        Some("bundle") => match bundle(
            args.iter().any(|a| a == "--debug"),
            args.iter().any(|a| a == "--sign"),
            args.iter().any(|a| a == "--notarize"),
        ) {
            Ok(app) => {
                println!("{}", app.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("bundle failed: {e}");
                ExitCode::FAILURE
            }
        },
        Some("release") => match release(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("release failed: {e}");
                ExitCode::FAILURE
            }
        },
        Some("check") => match check() {
            Ok(()) => {
                println!("all checks passed");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("check failed: {e}");
                ExitCode::FAILURE
            }
        },
        Some("codegen") => {
            let check = args.iter().any(|a| a == "--check");
            let path = root().join("contracts/hermes-v0.23.5/gateway-contract.openrpc.json");
            let contract: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            let result = types_source(&contract).and_then(|t| {
                let m = methods_source(&contract, &t)?;
                Ok((t, m))
            });
            match result {
                Ok((types, methods)) => {
                    let dir = root().join("crates/talaria-protocol/src/generated");
                    let mut drift = false;
                    for (file, src) in [("types.rs", types), ("methods.rs", methods)] {
                        let out = dir.join(file);
                        if check {
                            if fs::read_to_string(&out).ok().as_deref() != Some(src.as_str()) {
                                eprintln!(
                                    "codegen drift: {} is stale; run `cargo xtask codegen`",
                                    out.display()
                                );
                                drift = true;
                            }
                        } else {
                            fs::create_dir_all(&dir).unwrap();
                            fs::write(&out, src).unwrap();
                            println!("wrote {}", out.display());
                        }
                    }
                    if drift {
                        ExitCode::FAILURE
                    } else {
                        ExitCode::SUCCESS
                    }
                }
                Err(e) => {
                    eprintln!("codegen failed: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: cargo xtask check | codegen [--check] | bundle [--debug] [--sign] [--notarize] | release [--publish]");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod release_notes_tests {
    #[test]
    fn a_versions_notes_are_its_section_only() {
        let n = super::release_notes("0.1.9", false).expect("a section");
        assert!(n.starts_with("Only the models you want") && n.contains("### Fixed"));
        assert!(!n.contains("<!--") && !n.contains("0.1.8") && !n.contains("\n## "));
        assert!(super::release_notes("9.9.9", false).is_none());
        // A beta's are "Unreleased", empty right after a stable release.
        let n = super::release_notes("9.9.9-beta.1", true).expect("Unreleased");
        assert!(!n.contains("## 0.") && !n.contains("<!--"), "{n}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(v: &str) -> String {
        format!("<item>\n<sparkle:shortVersionString>{v}</sparkle:shortVersionString>\n</item>")
    }

    #[test]
    fn versions_order_and_take_sparkles_form() {
        let all = [
            "0.3.2",
            "0.3.10",
            "0.4.0-beta.1",
            "0.4.0-beta.2",
            "0.4.0-beta.10",
            "0.4.0",
            "0.4.1-beta.1",
        ]
        .map(|v| Version::parse(v).unwrap());
        assert!(all.windows(2).all(|w| w[0].order() < w[1].order()));
        assert_eq!(
            (all[0].build(), all[2].build()),
            ("0.3.2".into(), "0.4.0b1".into())
        );
        for bad in [
            "",
            "0.4",
            "0.4.0-rc.1",
            "0.4.0-beta",
            "0.4.0-beta.",
            "0.4.0b1",
            "+1.0.0",
        ] {
            // Two numbers are fine for a local try-out.
            assert_eq!(Version::parse(bad).is_ok(), bad == "0.4", "{bad}");
        }
    }

    #[test]
    fn the_beta_feed_keeps_the_newest_of_each_kind() {
        let after = |new: &str, published: &[&str]| {
            let old: Vec<String> = published.iter().map(|v| item(v)).collect();
            beta_items(&item(new), &appcast(&old))
        };
        assert_eq!(after("0.4.0", &[]), [item("0.4.0")]);
        assert_eq!(
            after("0.5.0-beta.1", &["0.4.0"]),
            [item("0.4.0"), item("0.5.0-beta.1")]
        );
        assert_eq!(
            after("0.5.0-beta.2", &["0.4.0", "0.5.0-beta.1"]),
            [item("0.4.0"), item("0.5.0-beta.2")]
        );
        // A stable fix while a beta is out leaves the beta in place.
        assert_eq!(
            after("0.4.1", &["0.4.0", "0.5.0-beta.2"]),
            [item("0.4.1"), item("0.5.0-beta.2")]
        );
    }
}
