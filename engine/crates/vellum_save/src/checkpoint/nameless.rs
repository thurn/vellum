//! What a save calls the definitions with no name, which a copy of a face-down permanent has
//! ([`vellum_card::FACE_DOWN_COPY`] and its twins). A game may hold several of them, so each has a
//! word of its own here, and the plain 2/2 keeps the empty name that older saves gave it.

use vellum_card::{
    CardDef, FACE_DOWN_ARTIFACT_5_5_CARD, FACE_DOWN_COPY, FACE_DOWN_LAND_CARDS,
    FACE_DOWN_SPEC_CARDS, FACE_DOWN_TYPED_CARDS, FACE_DOWN_WARD_CARD,
};
use vellum_engine::{CardId, CardIx, GameTable};

/// The definitions with no name, by what a save calls each.
static NAMELESS: [(&str, &CardDef); 11] = [
    ("", &FACE_DOWN_COPY),
    ("(face down, ward)", &FACE_DOWN_WARD_CARD),
    ("(face down, 5/5 artifact)", &FACE_DOWN_ARTIFACT_5_5_CARD),
    ("(face down, Cyberman)", &FACE_DOWN_TYPED_CARDS[0]),
    ("(face down, Horror)", &FACE_DOWN_TYPED_CARDS[1]),
    ("(face down, noted name)", &FACE_DOWN_SPEC_CARDS[0]),
    ("(face down, Plains)", &FACE_DOWN_LAND_CARDS[0]),
    ("(face down, Island)", &FACE_DOWN_LAND_CARDS[1]),
    ("(face down, Swamp)", &FACE_DOWN_LAND_CARDS[2]),
    ("(face down, Mountain)", &FACE_DOWN_LAND_CARDS[3]),
    ("(face down, Forest)", &FACE_DOWN_LAND_CARDS[4]),
];

/// What a save calls the definition at `card`: a card by its decklist entry, which says the
/// colors marked on it.
pub(super) fn saved_name(t: &GameTable, card: impl CardId) -> &'static str {
    let def = t.def(card);
    if !def.name.is_empty() {
        return t.entry_name(card);
    }
    (NAMELESS.iter())
        .find(|(_, nameless)| std::ptr::eq(*nameless, def))
        .map_or("", |&(word, _)| word)
}

/// The game index of the definition a save calls `name`, if the game has it.
pub(super) fn index_saved(t: &GameTable, name: &str) -> Option<CardIx> {
    match NAMELESS.iter().find(|&&(word, _)| word == name) {
        Some((_, def)) => t.index_of(def),
        None => t.index_named(name),
    }
}
