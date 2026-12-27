//! Tests of the formats' rules.

use super::*;
use crate::format::fixtures::{COMMANDER_FORMAT, SHARED_ZONES_FORMAT};

#[test]
fn each_getter_answers_for_every_format() {
    for format in [Format::CONSTRUCTED, SHARED_ZONES_FORMAT, COMMANDER_FORMAT] {
        assert_eq!(Format::new(format.rules()), format);
        assert!(format.seats().contains(2));
        assert_eq!(format.teams(), Teams::None);
        assert_eq!(format.opening_hand(), 7);
        assert_eq!(format.maximum_hand(), 7);
        assert_eq!(format.lands_each_turn(), 1);
        assert_eq!(format.starting_player(), StartingPlayer::PlayOrDraw);
        assert_eq!(format.first_draw(2), FirstDraw::SkippedByStartingPlayer);
        assert_eq!(format.first_draw(3), FirstDraw::NobodySkips);
        assert_eq!(format.turn(), &TurnStep::ALL);
    }
    for format in [Format::CONSTRUCTED, SHARED_ZONES_FORMAT] {
        assert_eq!(format.starting_life(), 20);
        assert_eq!(
            format.losses(),
            Losses {
                life: 0,
                empty_library: true,
                poison: 10,
                commander_damage: None,
            }
        );
    }

    let constructed = Format::CONSTRUCTED;
    assert_eq!(constructed.zones(), ZoneRule::PerPlayer);
    assert_eq!(
        constructed.simultaneous_draws(),
        SimultaneousDraws::Together
    );
    assert_eq!(constructed.mulligan(), Mulligan::London);
    assert_eq!(
        constructed.decks(),
        &[DeckRole::Library, DeckRole::Sideboard]
    );
    assert_eq!(constructed.minimum_deck(), Some(60));
    assert_eq!(constructed.maximum_sideboard(), 15);
    assert_eq!(constructed.seats(), SeatRange { min: 2, max: 6 });

    let shared = SHARED_ZONES_FORMAT;
    assert_ne!(shared, constructed);
    assert_eq!(shared.zones(), ZoneRule::SharedLibraryAndGraveyard);
    assert_eq!(
        shared.simultaneous_draws(),
        SimultaneousDraws::OneAtATimeFromActivePlayer
    );
    assert_eq!(shared.mulligan(), Mulligan::LondonWithFreeRedraw);
    assert_eq!(shared.decks(), &[DeckRole::SharedLibrary]);
    assert_eq!(shared.minimum_deck(), None);
    assert_eq!(shared.maximum_sideboard(), 0);
    assert_eq!(shared.seats(), SeatRange { min: 2, max: 2 });

    let commander = COMMANDER_FORMAT;
    assert_ne!(commander, constructed);
    assert_ne!(commander, shared);
    assert_eq!(commander.zones(), ZoneRule::PerPlayer);
    assert_eq!(commander.simultaneous_draws(), SimultaneousDraws::Together);
    assert_eq!(commander.mulligan(), Mulligan::London);
    assert_eq!(commander.starting_life(), 40);
    assert_eq!(
        commander.decks(),
        &[DeckRole::Commander, DeckRole::Library, DeckRole::Companion]
    );
    assert_eq!(commander.minimum_deck(), None);
    assert_eq!(commander.maximum_sideboard(), 1);
    assert_eq!(commander.seats(), SeatRange { min: 2, max: 6 });
    assert_eq!(
        commander.losses(),
        Losses {
            life: 0,
            empty_library: true,
            poison: 10,
            commander_damage: Some(21),
        }
    );
}

#[test]
fn a_mode_combines_choices_in_a_constant() {
    const CUSTOM: Format = Format::new(FormatRules {
        seats: SeatRange { min: 3, max: 4 },
        mulligan: Mulligan::LondonWithFreeRedraw,
        starting_life: 25,
        minimum_deck: Some(40),
        maximum_sideboard: 5,
        ..Format::CONSTRUCTED.rules()
    });
    const LEADERS: Format = Format::new(FormatRules {
        decks: DeckRoles::CommanderAndLibrary,
        maximum_sideboard: 0,
        commander_damage: Some(12),
        ..CUSTOM.rules()
    });
    assert_eq!(CUSTOM.zones(), ZoneRule::PerPlayer);
    assert_eq!(CUSTOM.simultaneous_draws(), SimultaneousDraws::Together);
    assert_eq!(CUSTOM.mulligan(), Mulligan::LondonWithFreeRedraw);
    assert_eq!(CUSTOM.starting_life(), 25);
    assert_eq!(CUSTOM.minimum_deck(), Some(40));
    assert_eq!(CUSTOM.maximum_sideboard(), 5);
    assert_eq!(CUSTOM.seats(), SeatRange { min: 3, max: 4 });
    assert_eq!(CUSTOM.losses(), Format::CONSTRUCTED.losses());

    assert_eq!(LEADERS.decks(), &[DeckRole::Commander, DeckRole::Library]);
    assert_eq!(LEADERS.losses().commander_damage, Some(12));
}

#[test]
fn invalid_format_choices_are_refused() {
    let regular = Format::CONSTRUCTED.rules();
    let shared = SHARED_ZONES_FORMAT.rules();
    let commander = COMMANDER_FORMAT.rules();
    for rules in [
        FormatRules {
            seats: SeatRange { min: 1, max: 2 },
            ..regular
        },
        FormatRules {
            seats: SeatRange { min: 4, max: 3 },
            ..regular
        },
        FormatRules {
            seats: SeatRange { min: 2, max: 7 },
            ..regular
        },
        FormatRules {
            seats: regular.seats,
            ..shared
        },
        FormatRules {
            starting_life: 0,
            ..regular
        },
        FormatRules {
            minimum_deck: Some(0),
            ..regular
        },
        FormatRules {
            maximum_sideboard: 16,
            ..regular
        },
        FormatRules {
            maximum_sideboard: 0,
            ..regular
        },
        FormatRules {
            maximum_sideboard: 1,
            ..shared
        },
        FormatRules {
            maximum_sideboard: 2,
            ..commander
        },
        FormatRules {
            zones: ZoneRule::PerPlayer,
            ..shared
        },
        FormatRules {
            decks: DeckRoles::Library,
            ..shared
        },
        FormatRules {
            commander_damage: Some(21),
            ..regular
        },
        FormatRules {
            commander_damage: Some(21),
            ..shared
        },
        FormatRules {
            commander_damage: None,
            ..commander
        },
        FormatRules {
            commander_damage: Some(0),
            ..commander
        },
    ] {
        assert!(
            std::panic::catch_unwind(|| Format::new(rules)).is_err(),
            "accepted {rules:?}"
        );
    }
}
