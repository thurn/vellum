//! Dandân uses one library and one graveyard for both players.

use vellum_module::{
    Deck, DeckList, DeckRole, DeckRoles, Format, FormatRules, Mode, Mulligan, SeatRange,
    StartingLife, StartingPlayer, Teams, ZoneRule,
};

// The Secret Lair Dandân decklist, published by Wizards of the Coast on March 15, 2026.
const LIBRARY: &[(u8, &str)] = &[
    (10, "Dandân"),
    (20, "Island"),
    (8, "Memory Lapse"),
    (4, "Accumulated Knowledge"),
    (2, "Magical Hack"),
    (2, "Mystic Sanctuary"),
    (2, "Brainstorm"),
    (2, "Capture of Jingzhou"),
    (2, "Chart a Course"),
    (2, "Control Magic"),
    (2, "Crystal Spray"),
    (2, "Day's Undoing"),
    (2, "Mental Note"),
    (2, "Metamorphose"),
    (2, "Predict"),
    (2, "Telling Time"),
    (2, "Unsubstantiate"),
    (2, "Halimar Depths"),
    (2, "Haunted Fengraf"),
    (2, "Lonely Sandbar"),
    (2, "Remote Isle"),
    (2, "The Surgical Bay"),
    (2, "Svyelunite Temple"),
];

pub const MODES: &[Mode] = &[Mode::new(
    "dandan",
    || words::title().into(),
    Format::new(FormatRules {
        zones: ZoneRule::SharedLibraryAndGraveyard,
        mulligan: Mulligan::LondonWithFreeRedraw,
        seats: SeatRange { min: 2, max: 2 },
        starting_life: StartingLife::Each(20),
        decks: DeckRoles::SharedLibrary,
        minimum_deck: None,
        maximum_sideboard: 0,
        commander_damage: None,
        poison: 10,
        starts: StartingPlayer::PlayOrDraw,
        teams: Teams::None,
    }),
    &[Deck {
        key: "forgetful-fish",
        title: "Dandân",
        lists: &[DeckList {
            role: DeckRole::SharedLibrary,
            cards: LIBRARY,
        }],
    }],
)];

/// Typed messages from this module's Fluent files.
pub mod words {
    use vellum_module as message_api;

    include!(concat!(env!("OUT_DIR"), "/words.rs"));
}
