//! An anchor word before the abilities it marks ([`Face::anchors`]; see CR 614.12c).

use super::render_ability_of;
use crate::ability::Designation;
use crate::definition::{CardDef, Face, FaceIx};

/// The paragraph `text` of an ability after the anchor word it is marked with.
pub(super) fn anchored(face: &Face, word: u8, text: &str) -> String {
    format!("{} — {text}", face.anchors[usize::from(word)])
}

/// What choosing the anchor word at `word` gives a permanent with `face` of `def`: each ability
/// the word marks, after the word, as "Sultai — Whenever a counter is put on ...".
pub fn render_anchor(def: &CardDef, face: FaceIx, word: u8) -> String {
    let printed = def.face(face);
    printed
        .abilities
        .iter()
        .filter(|ability| ability.designation() == Designation::Anchor(word))
        .map(|ability| anchored(printed, word, &render_ability_of(def, face, ability)))
        .collect::<Vec<_>>()
        .join("\n")
}
