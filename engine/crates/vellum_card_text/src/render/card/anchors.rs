//! An anchor word before the abilities it marks ([`Face::anchors`]; see CR 614.12c).

use super::render_ability_of;
use crate::ability::Designation;
use crate::definition::{CardDef, Face, FaceIx};

/// The paragraph `text` of an ability after the anchor word it is marked with.
pub(super) fn anchored(face: &Face, word: u8, text: &str) -> String {
    format!("{} — {text}", face.anchors[usize::from(word)])
}

/// What choosing the anchor word at `word` gives a permanent with `face` of `def`: each ability
/// the word marks, after the word, as "Sultai — Whenever a counter is put on ...". The word alone, as
/// "War", where the face marks no ability with its words, since each player chooses one
/// ([`crate::ChosenKind::WordOfEach`]).
pub fn render_anchor(def: &CardDef, face: FaceIx, word: u8) -> String {
    let printed = def.face(face);
    let marks = |ability: &crate::Ability| matches!(ability.designation(), Designation::Anchor(_));
    if !printed.abilities.iter().any(marks) {
        let mut word = printed.anchors[usize::from(word)].to_owned();
        if let Some(first) = word.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        return word;
    }
    printed
        .abilities
        .iter()
        .filter(|ability| ability.designation() == Designation::Anchor(word))
        .map(|ability| anchored(printed, word, &render_ability_of(def, face, ability)))
        .collect::<Vec<_>>()
        .join("\n")
}
