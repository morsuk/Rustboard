pub mod json;

use std::cell::RefCell;
use std::collections::HashMap;

use leptos::prelude::window;

use crate::app::storage;
use json::{parse, Json};

const EN_JSON: &str = include_str!("../../lang/en.json");
const PL_JSON: &str = include_str!("../../lang/pl.json");

#[derive(Clone, Debug)]
pub struct Pack {
    pub code: String,
    pub name: String,
    plural: String,
    strings: HashMap<String, String>,
}

thread_local! {
    static PACKS: RefCell<Vec<Pack>> = const { RefCell::new(Vec::new()) };
    static CURRENT: RefCell<String> = RefCell::new("en".to_string());
}

pub fn parse_pack(text: &str) -> Result<Pack, String> {
    let root = parse(text)?;
    let meta = root.get("meta").ok_or("missing \"meta\" object")?;
    let code = meta
        .get("code")
        .and_then(Json::as_str)
        .map(|c| c.trim().to_lowercase())
        .filter(|c| !c.is_empty())
        .ok_or("meta.code is missing")?;
    let name = meta
        .get("name")
        .and_then(Json::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| code.clone());
    let plural = meta.get("plural").and_then(Json::as_str).unwrap_or("en").to_string();
    let strings: HashMap<String, String> = root
        .get("strings")
        .ok_or("missing \"strings\" object")?
        .entries()
        .iter()
        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
        .collect();
    if strings.is_empty() {
        return Err("the pack has no strings".to_string());
    }
    Ok(Pack { code, name, plural, strings })
}

fn upsert(pack: Pack) {
    PACKS.with(|packs| {
        let mut packs = packs.borrow_mut();
        match packs.iter().position(|p| p.code == pack.code) {
            Some(i) => packs[i] = pack,
            None => packs.push(pack),
        }
    });
}

pub fn init() {
    for source in [EN_JSON, PL_JSON] {
        if let Ok(pack) = parse_pack(source) {
            upsert(pack);
        }
    }
    for code in storage::saved_pack_codes() {
        if let Some(text) = storage::load_pack(&code) {
            if let Ok(pack) = parse_pack(&text) {
                upsert(pack);
            }
        }
    }
    let wanted = storage::load_language().unwrap_or_else(|| {
        window()
            .navigator()
            .language()
            .map(|l| l.to_lowercase())
            .unwrap_or_default()
    });
    let code = PACKS
        .with(|packs| {
            let packs = packs.borrow();
            packs
                .iter()
                .find(|p| p.code == wanted)
                .or_else(|| packs.iter().find(|p| wanted.starts_with(&format!("{}-", p.code))))
                .map(|p| p.code.clone())
        })
        .unwrap_or_else(|| "en".to_string());
    CURRENT.with(|c| *c.borrow_mut() = code);
}

pub fn current_code() -> String {
    CURRENT.with(|c| c.borrow().clone())
}

pub fn languages() -> Vec<(String, String)> {
    PACKS.with(|packs| packs.borrow().iter().map(|p| (p.code.clone(), p.name.clone())).collect())
}

pub fn set_language(code: &str) -> bool {
    let exists = PACKS.with(|packs| packs.borrow().iter().any(|p| p.code == code));
    if exists {
        CURRENT.with(|c| *c.borrow_mut() = code.to_string());
        storage::save_language(code);
    }
    exists
}


pub fn import_pack(text: &str) -> Result<String, String> {
    let pack = parse_pack(text)?;
    let code = pack.code.clone();
    storage::save_pack(&code, text);
    upsert(pack);
    Ok(code)
}


pub fn template_json() -> &'static str {
    EN_JSON
}

fn lookup(code: &str, key: &str) -> Option<String> {
    PACKS.with(|packs| {
        packs
            .borrow()
            .iter()
            .find(|p| p.code == code)
            .and_then(|p| p.strings.get(key).cloned())
    })
}


pub fn t(key: &str) -> String {
    let code = current_code();
    lookup(&code, key).unwrap_or_else(|| key.to_string())
}


pub fn tf(key: &str, args: &[(&str, String)]) -> String {
    let mut text = t(key);
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

fn plural_category(rule: &str, n: usize) -> &'static str {
    match rule {
        "pl" => {
            if n == 1 {
                "one"
            } else if (2..=4).contains(&(n % 10)) && !(12..=14).contains(&(n % 100)) {
                "few"
            } else {
                "many"
            }
        }
        _ => {
            if n == 1 {
                "one"
            } else {
                "other"
            }
        }
    }
}


pub fn t_plural(base: &str, n: usize) -> String {
    let code = current_code();
    let rule = PACKS.with(|packs| {
        packs
            .borrow()
            .iter()
            .find(|p| p.code == code)
            .map(|p| p.plural.clone())
            .unwrap_or_else(|| "en".to_string())
    });
    let text = lookup(&code, &format!("{base}#{}", plural_category(&rule, n)))
        .or_else(|| lookup(&code, &format!("{base}#other")))
        .or_else(|| lookup("en", &format!("{base}#{}", plural_category("en", n))))
        .unwrap_or_else(|| base.to_string());
    text.replace("{n}", &n.to_string())
}
