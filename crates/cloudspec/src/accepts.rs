//! The accepted list (`translation/accepts.yaml`, `cloudspec-accepts/1`): the workload kinds and
//! shapes cloudspec accepts, the roles a unit may ask for and, per inbound translator, the source
//! kinds it maps with the refusal name of each one it does not. The file is compiled into the
//! binary, so a translator decides by the committed list and by nothing else.

use std::sync::OnceLock;

use serde_norway::Value;

use crate::yaml::{at, entries, seq, str_at};

pub const TEXT: &str = include_str!("../../../translation/accepts.yaml");

fn list() -> &'static Value {
    static LIST: OnceLock<Value> = OnceLock::new();
    LIST.get_or_init(|| serde_norway::from_str(TEXT).expect("translation/accepts.yaml parses"))
}

/// A role on the list: its name as listed (`model-route:<name>` for a pattern), the argument a
/// pattern role takes, the workload kinds it is for (empty: any) and what it grants.
pub struct Role {
    pub listed: String,
    pub arg: Option<String>,
    pub kinds: Vec<String>,
    pub grants: String,
    /// The construct of the architecture it maps to: `package.runtime`, `needs`, `frontend`,
    /// `image` or nothing.
    pub to: String,
    /// For `to: needs`: the contract and the field that holds the argument.
    pub contract: Option<String>,
    pub arg_field: Option<String>,
    /// For a UI role (`ui: {key, export?}`): the key of the bundle binding's `ui:` that names
    /// the unit (`<unit>`: the unit's name), and the export a built-in UI serves.
    pub ui_key: Option<String>,
    pub ui_export: Option<String>,
}

/// The listed role of a name: an exact entry, or an entry `<prefix>:<name>` whose prefix matches.
pub fn role(name: &str) -> Option<Role> {
    let roles = entries(list().get("roles"));
    let (listed, r, arg) = roles
        .iter()
        .find(|(k, _)| *k == name)
        .map(|(k, r)| (*k, *r, None))
        .or_else(|| {
            let (prefix, arg) = name.split_once(':')?;
            if arg.is_empty() {
                return None;
            }
            roles
                .iter()
                .find(|(k, _)| k.strip_suffix(":<name>") == Some(prefix))
                .map(|(k, r)| (*k, *r, Some(arg.to_owned())))
        })?;
    let grants = str_at(r, &["grants"]).unwrap_or("").to_owned();
    Some(Role {
        listed: listed.to_owned(),
        grants: match &arg {
            Some(a) => grants.replace("<name>", a),
            None => grants,
        },
        arg,
        to: str_at(r, &["to"]).unwrap_or("").to_owned(),
        contract: str_at(r, &["contract"]).map(Into::into),
        arg_field: str_at(r, &["arg"]).map(Into::into),
        ui_key: str_at(r, &["ui", "key"]).map(Into::into),
        ui_export: str_at(r, &["ui", "export"]).map(Into::into),
        kinds: seq(r.get("kinds"))
            .iter()
            .filter_map(|k| k.as_str().map(Into::into))
            .collect(),
    })
}

/// The workload kind a translator maps a source unit kind to, or the refusal name and note.
pub fn unit_kind(translator: &str, kind: &str) -> Result<String, (String, String)> {
    let kinds = at(list(), &["translators", translator, "unit_kinds"]);
    let mapped: Vec<&str> = entries(kinds)
        .into_iter()
        .filter(|(_, v)| v.get("to").is_some())
        .map(|(k, _)| k)
        .collect();
    match kinds.and_then(|k| k.get(kind)) {
        Some(v) => match (str_at(v, &["to"]), str_at(v, &["refused"])) {
            (Some(to), _) => Ok(to.to_owned()),
            (None, rule) => Err((
                rule.unwrap_or("unit_kind").to_owned(),
                str_at(v, &["note"]).unwrap_or("").to_owned(),
            )),
        },
        None => Err((
            "unit_kind".into(),
            format!(
                "not on translation/accepts.yaml; mapped unit kinds: {}",
                mapped.join(", ")
            ),
        )),
    }
}

/// The construct a translator maps a source check kind to, if it is on the list.
pub fn check_kind(translator: &str, kind: &str) -> Option<&'static str> {
    str_at(
        list(),
        &["translators", translator, "check_kinds", kind, "to"],
    )
}

/// The check kinds a translator maps, for a refusal note.
pub fn check_kinds(translator: &str) -> Vec<&'static str> {
    entries(at(list(), &["translators", translator, "check_kinds"]))
        .into_iter()
        .map(|(k, _)| k)
        .collect()
}

/// The workload kind a translator maps a unit's code kind to (`code_kinds.<kind>.to`), and the
/// `to` of the role the unit must also hold (`needs_role`), if the kind is on the list.
pub fn code_kind(translator: &str, kind: &str) -> Option<(&'static str, Option<&'static str>)> {
    let c = at(list(), &["translators", translator, "code_kinds", kind])?;
    Some((str_at(c, &["to"])?, str_at(c, &["needs_role"])))
}

/// The workload shape a translator maps a source shape to, if it is on the list.
pub fn unit_shape(translator: &str, shape: &str) -> Option<&'static str> {
    str_at(list(), &["translators", translator, "shapes", shape, "to"])
}

/// One Interface port a translator knows (`interface_ports.<name>`): the protocol of the export
/// that binds it, and the operation kind the export's interface must have for it (none: any).
pub struct InterfacePort {
    pub name: &'static str,
    pub protocol: &'static str,
    pub needs: Option<&'static str>,
}

/// The Interface ports a translator knows, in the order listed.
pub fn interface_ports(translator: &str) -> Vec<InterfacePort> {
    entries(at(list(), &["translators", translator, "interface_ports"]))
        .into_iter()
        .filter_map(|(name, v)| {
            Some(InterfacePort {
                name,
                protocol: str_at(v, &["protocol"])?,
                needs: str_at(v, &["needs"]),
            })
        })
        .collect()
}

/// The source shapes a translator maps, for a refusal note.
pub fn unit_shapes(translator: &str) -> Vec<&'static str> {
    entries(at(list(), &["translators", translator, "shapes"]))
        .into_iter()
        .map(|(k, _)| k)
        .collect()
}
