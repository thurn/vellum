//! Rules chosen by the card integration tests that deal their own tables.

use vellum_kernel::format::{DeckRoles, Format, FormatRules, Mulligan, SeatRange, ZoneRule};

pub(crate) const SHARED_ZONES_FORMAT: Format = Format::new(FormatRules {
    zones: ZoneRule::SharedLibraryAndGraveyard,
    mulligan: Mulligan::LondonWithFreeRedraw,
    seats: SeatRange { min: 2, max: 2 },
    starting_life: 20,
    decks: DeckRoles::SharedLibrary,
    minimum_deck: None,
    maximum_sideboard: 0,
    commander_damage: None,
});

pub(crate) const COMMANDER_FORMAT: Format = Format::new(FormatRules {
    zones: ZoneRule::PerPlayer,
    mulligan: Mulligan::London,
    seats: SeatRange { min: 2, max: 6 },
    starting_life: 40,
    decks: DeckRoles::CommanderLibraryAndCompanion,
    minimum_deck: None,
    maximum_sideboard: 1,
    commander_damage: Some(21),
});
