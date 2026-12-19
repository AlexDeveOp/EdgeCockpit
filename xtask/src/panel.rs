//! Turns the + XL profile bundle into `panel/default.json`, the layout the panel starts with.

use std::collections::BTreeMap;

use anyhow::{Context as _, Result};
use base64::Engine as _;
use serde_json::{json, Map, Value};

use crate::profiles::page_directory;

pub const DEFAULT_LAYOUT: &str = "panel/default.json";
pub const SOURCE: &str = "profiles/EdgeCockpit Plus XL.streamDeckProfile";

/// `entries` are the files of the bundle, by their path inside it.
pub fn layout(entries: &[(String, Vec<u8>)]) -> Result<String> {
    let files: BTreeMap<&str, &[u8]> = entries
        .iter()
        .map(|(path, contents)| (path.as_str(), contents.as_slice()))
        .collect();
    let (root, top) = files
        .iter()
        .find_map(|(path, contents)| {
            let root = path.strip_suffix("/manifest.json")?;
            (!root.contains('/')).then_some((root, contents))
        })
        .context("the + XL bundle has no manifest")?;
    let top: Value = serde_json::from_slice(top)?;
    let pages: Vec<String> = top["Pages"]["Pages"]
        .as_array()
        .context("the + XL bundle has no pages")?
        .iter()
        .filter_map(|page| page.as_str().map(str::to_lowercase))
        .collect();

    let mut layers = Map::new();
    let mut waiting = pages.clone();
    while let Some(id) = waiting.pop() {
        if layers.contains_key(&id) {
            continue;
        }
        let directory = format!("{root}/Profiles/{}", page_directory(&id));
        let manifest = files
            .get(format!("{directory}/manifest.json").as_str())
            .with_context(|| format!("the + XL bundle lacks its page {id}"))?;
        let page: Value = serde_json::from_slice(manifest)?;
        let (mut keys, mut dials) = (Map::new(), Map::new());
        for controller in page["Controllers"].as_array().into_iter().flatten() {
            let is_dial = controller["Type"] == "Encoder";
            for (position, action) in controller["Actions"].as_object().into_iter().flatten() {
                let mut slot = json!({ "uuid": action["UUID"], "settings": action["Settings"] });
                if let Some(folder) = action["Settings"]["ProfileUUID"].as_str() {
                    waiting.push(folder.to_lowercase());
                }
                if let Some(image) = action["States"][0]["Image"].as_str() {
                    let png = files
                        .get(format!("{directory}/{image}").as_str())
                        .with_context(|| format!("the + XL bundle lacks {image}"))?;
                    let png = base64::engine::general_purpose::STANDARD.encode(png);
                    slot["image"] = json!(format!("data:image/png;base64,{png}"));
                }
                if is_dial {
                    let index = position.split(',').next().unwrap_or(position);
                    dials.insert(index.to_owned(), slot);
                } else {
                    keys.insert(position.to_owned(), slot);
                }
            }
        }
        layers.insert(
            id,
            json!({ "name": page["Name"], "keys": keys, "dials": dials }),
        );
    }
    Ok(json!({ "version": 1, "pages": pages, "layers": layers }).to_string())
}
