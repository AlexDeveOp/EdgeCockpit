//! The panel's own layout file: pages and folders, with the action on each key and dial.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::keys::ACTION_PREFIX;

pub const COLUMNS: u32 = 9;
pub const ROWS: u32 = 4;
pub const DIALS: u32 = 6;

pub const OPEN_CHILD: &str = "com.elgato.streamdeck.profile.openchild";
pub const BACK_TO_PARENT: &str = "com.elgato.streamdeck.profile.backtoparent";

// Layouts made with the official plugin's actions can be imported: the actions have the same names.
const OFFICIAL_PREFIX: &str = "com.cloudimperiumgames.stardeck.";
const OFFICIAL_PROFILE: &str = "StarDeck ";
const PROFILE_PREFIX: &str = "EdgeCockpit ";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Key,
    Dial,
}

impl Kind {
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "k" => Some(Kind::Key),
            "d" => Some(Kind::Dial),
            _ => None,
        }
    }

    #[must_use]
    pub fn letter(self) -> &'static str {
        match self {
            Kind::Key => "k",
            Kind::Dial => "d",
        }
    }

    /// Reads a position, `column,row` for a key and the index for a dial, if the deck has it.
    #[must_use]
    pub fn coordinates(self, position: &str) -> Option<(u32, u32)> {
        let (column, row) = match self {
            Kind::Key => position.split_once(',')?,
            Kind::Dial => (position, "0"),
        };
        let one_digit = |text: &str| {
            (text.len() == 1)
                .then(|| text.parse::<u32>().ok())
                .flatten()
        };
        let (column, row) = (one_digit(column)?, one_digit(row)?);
        let (columns, rows) = match self {
            Kind::Key => (COLUMNS, ROWS),
            Kind::Dial => (DIALS, 1),
        };
        (column < columns && row < rows).then_some((column, row))
    }

    /// Whether `uuid` is one of this plugin's actions for a key or for a dial.
    #[must_use]
    pub fn accepts(self, uuid: &str) -> bool {
        uuid.strip_prefix(ACTION_PREFIX).is_some_and(|name| {
            !name.is_empty()
                && name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
                && name.starts_with("encoder-") == (self == Kind::Dial)
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub uuid: String,
    #[serde(default = "no_settings")]
    pub settings: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

fn no_settings() -> Value {
    json!({})
}

impl Slot {
    /// Whether the plugin draws this slot; a folder key belongs to the panel itself.
    #[must_use]
    pub fn is_ours(&self) -> bool {
        self.uuid.starts_with(ACTION_PREFIX)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub keys: BTreeMap<String, Slot>,
    #[serde(default)]
    pub dials: BTreeMap<String, Slot>,
}

impl Layer {
    #[must_use]
    pub fn slots(&self, kind: Kind) -> &BTreeMap<String, Slot> {
        match kind {
            Kind::Key => &self.keys,
            Kind::Dial => &self.dials,
        }
    }

    pub fn slots_mut(&mut self, kind: Kind) -> &mut BTreeMap<String, Slot> {
        match kind {
            Kind::Key => &mut self.keys,
            Kind::Dial => &mut self.dials,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub version: u32,
    pub pages: Vec<String>,
    pub layers: BTreeMap<String, Layer>,
}

impl Profile {
    /// Reads a layout, adopts one made with the official plugin and drops what this deck can't hold.
    ///
    /// # Errors
    /// When the text is not a layout, or a page is missing.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut profile: Profile =
            serde_json::from_str(text).map_err(|error| format!("not a panel layout: {error}"))?;
        if profile.version != 1 {
            return Err(format!("unknown layout version {}", profile.version));
        }
        if profile.pages.is_empty() {
            return Err("the layout has no pages".to_owned());
        }
        if let Some(page) = profile
            .pages
            .iter()
            .find(|page| !profile.layers.contains_key(*page))
        {
            return Err(format!("the layout lacks its page {page}"));
        }
        if profile.layers.keys().any(|id| id.contains('|')) {
            return Err("the layout has a page with a bad name".to_owned());
        }
        for layer in profile.layers.values_mut() {
            for kind in [Kind::Key, Kind::Dial] {
                let slots = layer.slots_mut(kind);
                slots.values_mut().for_each(adopt);
                slots.retain(|position, slot| {
                    let folder = kind == Kind::Key
                        && matches!(slot.uuid.as_str(), OPEN_CHILD | BACK_TO_PARENT);
                    kind.coordinates(position).is_some()
                        && slot.settings.is_object()
                        && (folder || kind.accepts(&slot.uuid))
                });
            }
        }
        Ok(profile)
    }
}

fn adopt(slot: &mut Slot) {
    if let Some(name) = slot.uuid.strip_prefix(OFFICIAL_PREFIX) {
        slot.uuid = format!("{ACTION_PREFIX}{name}");
    }
    let profile = slot
        .settings
        .get_mut(crate::profiles::SD_PROFILE)
        .and_then(|value| {
            let name = value.as_str()?.strip_prefix(OFFICIAL_PROFILE)?;
            Some(format!("{PROFILE_PREFIX}{name}"))
        });
    if let Some(name) = profile {
        slot.settings[crate::profiles::SD_PROFILE] = Value::String(name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_position_is_one_the_deck_has() {
        assert_eq!(Kind::Key.coordinates("8,3"), Some((8, 3)));
        assert_eq!(Kind::Dial.coordinates("5"), Some((5, 0)));
        for bad in ["9,0", "0,4", "0", "", "+1,0", "1,0,0", "00,0"] {
            assert_eq!(Kind::Key.coordinates(bad), None, "{bad}");
        }
        for bad in ["6", "0,0", "-1", ""] {
            assert_eq!(Kind::Dial.coordinates(bad), None, "{bad}");
        }
    }

    #[test]
    fn keys_and_dials_take_their_own_actions() {
        assert!(Kind::Key.accepts(crate::keys::GAUGE));
        assert!(!Kind::Dial.accepts(crate::keys::GAUGE));
        assert!(Kind::Dial.accepts(crate::keys::ENCODER_MASTER_MODE));
        assert!(!Kind::Key.accepts(crate::keys::ENCODER_MASTER_MODE));
        assert!(!Kind::Key.accepts(OPEN_CHILD));
        assert!(!Kind::Key.accepts(&format!("{ACTION_PREFIX}../x")));
    }

    #[test]
    fn a_layout_of_the_official_plugin_is_adopted() {
        let text = json!({
            "version": 1,
            "pages": ["a"],
            "layers": { "a": {
                "name": "Flight",
                "keys": {
                    "0,0": { "uuid": "com.cloudimperiumgames.stardeck.gauge",
                             "settings": { "sd_profile": "StarDeck Plus XL", "sd_page": 0, "label_text": "StarDeck mine" } },
                    "1,0": { "uuid": OPEN_CHILD, "settings": { "ProfileUUID": "b" } },
                    "2,0": { "uuid": "com.example.other.action", "settings": {} },
                    "9,9": { "uuid": "com.cloudimperiumgames.stardeck.gauge", "settings": {} },
                },
                "dials": { "0": { "uuid": "com.cloudimperiumgames.stardeck.encoder-ship" } },
            } },
        });
        let profile = Profile::parse(&text.to_string()).expect("a layout");
        let layer = &profile.layers["a"];
        assert_eq!(layer.keys.keys().collect::<Vec<_>>(), ["0,0", "1,0"]);
        let gauge = &layer.keys["0,0"];
        assert_eq!(gauge.uuid, crate::keys::GAUGE);
        assert_eq!(gauge.settings["sd_profile"], "EdgeCockpit Plus XL");
        assert_eq!(gauge.settings["label_text"], "StarDeck mine");
        assert_eq!(
            layer.dials["0"].uuid,
            format!("{ACTION_PREFIX}encoder-ship")
        );
    }

    #[test]
    fn a_broken_layout_is_refused() {
        for bad in [
            "",
            "{}",
            r#"{"version":1,"pages":[],"layers":{}}"#,
            r#"{"version":1,"pages":["a"],"layers":{}}"#,
            r#"{"version":2,"pages":["a"],"layers":{"a":{}}}"#,
            r#"{"version":1,"pages":["a|b"],"layers":{"a|b":{}}}"#,
        ] {
            assert!(Profile::parse(bad).is_err(), "{bad}");
        }
    }
}
