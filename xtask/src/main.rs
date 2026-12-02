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

/// `cargo xtask bundle [--debug]`: builds Talaria.app under target/bundle and ad-hoc signs it.
/// Notarized, Developer ID builds come with M2's release work.
fn bundle(debug: bool) -> Result<PathBuf, String> {
    use std::process::Command;
    let profile = if debug { "debug" } else { "release" };
    let mut build = Command::new("cargo");
    build
        .args(["build", "-p", "talaria-app"])
        .current_dir(root());
    if !debug {
        build.arg("--release");
    }
    if !build.status().map_err(|e| e.to_string())?.success() {
        return Err("cargo build failed".into());
    }
    let app = root().join("target/bundle/Talaria.app");
    let _ = fs::remove_dir_all(&app);
    let macos = app.join("Contents/MacOS");
    fs::create_dir_all(&macos).map_err(|e| e.to_string())?;
    fs::copy(
        root().join(format!("target/{profile}/talaria")),
        macos.join("Talaria"),
    )
    .map_err(|e| e.to_string())?;
    let version = env!("CARGO_PKG_VERSION");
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
  <key>CFBundleShortVersionString</key><string>{version}</string>
  <key>CFBundleVersion</key><string>{version}</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>SUFeedURL</key><string>https://github.com/Trimeego/talaria/releases/latest/download/appcast.xml</string>
  <key>SUPublicEDKey</key><string>Q4nExRfhl4eKUEAbmXL2vqMviRPi0Sb8n/kHhsePehE=</string>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
"#
    );
    fs::write(app.join("Contents/Info.plist"), plist).map_err(|e| e.to_string())?;
    let signed = Command::new("codesign")
        .args(["--force", "--deep", "--sign", "-"])
        .arg(&app)
        .status()
        .map_err(|e| e.to_string())?;
    if !signed.success() {
        return Err("codesign failed".into());
    }
    Ok(app)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("probe") => {
            let path = root().join("contracts/hermes-v0.23.5/gateway-contract.openrpc.json");
            probe(&serde_json::from_slice(&fs::read(&path).unwrap()).unwrap());
            ExitCode::SUCCESS
        }
        Some("bundle") => match bundle(args.iter().any(|a| a == "--debug")) {
            Ok(app) => {
                println!("{}", app.display());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("bundle failed: {e}");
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
            eprintln!("usage: cargo xtask codegen [--check]");
            ExitCode::FAILURE
        }
    }
}
