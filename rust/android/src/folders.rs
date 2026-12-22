//! Vault folder edits for the app's screens, as JSON operations, so `Core.editFolders` takes one
//! string like every other bridge call:
//!
//! - `{"op":"create","name":..,"parent":id?,"rule":choice?,"colour":..?}` → `{"id":..}`
//! - `{"op":"edit","id":..,"name":..?,"rule":choice?,"take":bool?,"colour":..?,"move":id?}` → `{}`
//! - `{"op":"remove","id":..,"keep":bool}` → `{"removed":[folder]}`
//! - `{"op":"starter"}` → `{"added":n}`: the starter folders that were missing
//! - `{"op":"restore"}` → `{}`: the last removed folder is back
//!
//! A rule choice is `{"kind":"auto"}`, `{"kind":"none"}` or `{"kind":"set","site":..?,"type":..?}`.
//! `move` 0 (or null) is the base folder. A colour is a palette name such as `poster-3`; "" clears it.

use stash_engine::rules::{RuleChoice, Tree};
use serde_json::{Value, json};

fn id_of(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
}

fn colour(v: &Value) -> Result<Option<String>, String> {
    match v {
        Value::Null => Ok(None),
        Value::String(c) if c.is_empty() => Ok(None),
        Value::String(c) if c.len() <= 32 && c.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'#') => Ok(Some(c.clone())),
        _ => Err("colour must be a palette name such as poster-3".into()),
    }
}

fn choice(v: &Value) -> Result<Option<RuleChoice>, String> {
    if v.is_null() {
        return Ok(None);
    }
    serde_json::from_value(v.clone()).map(Some).map_err(|e| format!("bad rule: {e}"))
}

/// Apply one operation to `t`. The caller saves the tree only when this succeeds.
pub fn apply(t: &mut Tree, op: &Value) -> Result<Value, String> {
    match op["op"].as_str().unwrap_or("") {
        "create" => {
            let parent = match &op["parent"] {
                Value::Null => None,
                p => Some(id_of(p).ok_or("bad parent folder")?).filter(|&p| p != 0),
            };
            let rule = choice(&op["rule"])?.unwrap_or(RuleChoice::Auto);
            let colour = colour(&op["colour"])?;
            let id = t.create(parent, op["name"].as_str().unwrap_or(""), &rule, colour)?;
            Ok(json!({ "id": id }))
        }
        "edit" => {
            let id = id_of(&op["id"]).ok_or("No such folder")?;
            t.get(id).ok_or("No such folder")?;
            if let Some(n) = op["name"].as_str() {
                t.rename(id, n)?;
            }
            if let Some(r) = choice(&op["rule"])? {
                if op["take"].as_bool().unwrap_or(false) { t.take_rule(id, &r)? } else { t.set_rule(id, &r)? }
            }
            if op.get("colour").is_some() {
                t.set_colour(id, colour(&op["colour"])?)?;
            }
            match op.get("move") {
                None | Some(Value::Null) => {}
                Some(m) => {
                    let to = id_of(m).ok_or("bad destination folder")?;
                    t.move_folder(id, (to != 0).then_some(to))?;
                }
            }
            Ok(json!({}))
        }
        "remove" => {
            let id = id_of(&op["id"]).ok_or("No such folder")?;
            let keep = op["keep"].as_bool().unwrap_or(true);
            Ok(json!({ "removed": t.remove(id, keep)? }))
        }
        "starter" => Ok(json!({ "added": t.add_starter() })),
        "restore" => t.restore_last().map(|()| json!({})),
        other => Err(format!("unknown folder operation “{other}”")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_edit_remove() {
        let mut t = Tree::default();
        let id = apply(&mut t, &json!({"op": "create", "name": "YouTube", "colour": "poster-2"})).unwrap()["id"].as_u64().unwrap();
        assert_eq!(t.get(id).unwrap().rule.as_ref().unwrap().host.as_deref(), Some("youtube.com"));
        assert_eq!(t.get(id).unwrap().colour.as_deref(), Some("poster-2"));

        apply(&mut t, &json!({"op": "edit", "id": id, "name": "Clips", "rule": {"kind": "set", "type": "audio"}})).unwrap();
        let f = t.get(id).unwrap();
        assert_eq!(f.name, "Clips");
        assert_eq!(f.rule.as_ref().unwrap().media, Some(stash_engine::rules::MediaType::Audio));

        apply(&mut t, &json!({"op": "edit", "id": id.to_string(), "colour": ""})).unwrap();
        assert_eq!(t.get(id).unwrap().colour, None);

        let sub = apply(&mut t, &json!({"op": "create", "name": "Live", "parent": id})).unwrap()["id"].as_u64().unwrap();
        apply(&mut t, &json!({"op": "edit", "id": sub, "move": 0})).unwrap();
        assert_eq!(t.get(sub).unwrap().parent, None);

        let r = apply(&mut t, &json!({"op": "remove", "id": id, "keep": false})).unwrap();
        assert_eq!(r["removed"].as_array().unwrap().len(), 1);
        assert!(t.get(id).is_none());
        apply(&mut t, &json!({"op": "restore"})).unwrap();
        assert_eq!(t.get(id).unwrap().name, "Clips");
        assert!(apply(&mut t, &json!({"op": "restore"})).is_err());
    }

    #[test]
    fn rejects_bad_input() {
        let mut t = Tree::default();
        assert!(apply(&mut t, &json!({"op": "create", "name": ""})).is_err());
        assert!(apply(&mut t, &json!({"op": "create", "name": "A", "colour": "url(x)"})).is_err());
        assert!(apply(&mut t, &json!({"op": "edit", "id": 99})).is_err());
        assert!(apply(&mut t, &json!({"op": "explode"})).is_err());
        assert!(apply(&mut t, &json!({"op": "create", "name": "A", "rule": {"kind": "bogus"}})).is_err());
    }
}
