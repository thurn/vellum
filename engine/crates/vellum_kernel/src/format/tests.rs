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
        assert_eq!(format.starting_life(Seat::P0), 20);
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
    assert_eq!(commander.starting_life(Seat::P0), 40);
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
        starting_life: StartingLife::Each(25),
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
    assert_eq!(CUSTOM.starting_life(Seat::P0), 25);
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
            starting_life: StartingLife::Each(0),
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

/// Two teams of two with every option off, in a game of exactly four.
const PAIRS: TeamRules = TeamRules {
    of_seat: [0, 0, 1, 1, 0, 0],
    shared_turns: false,
    shared_totals: false,
    leaders: [false; Seat::MAX],
    hands: TeamHands::Hidden,
    first_team_skips_draw: false,
    deploy_creatures: false,
};

/// Constructed's rules for `min` to `max` seats in `teams`.
const fn between(teams: TeamRules, min: u8, max: u8) -> FormatRules {
    FormatRules {
        seats: SeatRange { min, max },
        teams: Teams::Of(teams),
        ..Format::CONSTRUCTED.rules()
    }
}

#[test]
fn a_format_between_teams_sets_its_options() {
    const TEAMS: TeamRules = TeamRules {
        shared_turns: true,
        shared_totals: true,
        first_team_skips_draw: true,
        ..PAIRS
    };
    const FORMAT: Format = Format::new(FormatRules {
        starting_life: StartingLife::BySeat([30, 30, 25, 25, 0, 0]),
        starts: StartingPlayer::Seat(Seat::P2),
        poison: 15,
        ..between(TEAMS, 4, 4)
    });
    assert_eq!(FORMAT.teams(), Teams::Of(TEAMS));
    assert_eq!(FORMAT.starting_player(), StartingPlayer::Seat(Seat::P2));
    assert_eq!(FORMAT.losses().poison, 15);
    assert_eq!(FORMAT.first_draw(4), FirstDraw::SkippedByStartingPlayer);
    assert_eq!(
        Format::new(between(PAIRS, 4, 4)).first_draw(4),
        FirstDraw::NobodySkips
    );
    assert_eq!(
        [Seat::P0, Seat::P1, Seat::P2, Seat::P3].map(|seat| FORMAT.starting_life(seat)),
        [30, 30, 25, 25]
    );
    // Teams that sit apart are refused only where they act together.
    let apart = TeamRules {
        of_seat: [0, 1, 0, 1, 0, 1],
        ..PAIRS
    };
    let _ = Format::new(between(apart, 2, 6));
}

/// `new` refuses each with the message, which a constant's evaluation reports as a compile error.
#[test]
fn invalid_teams_are_refused() {
    let free = Format::CONSTRUCTED.rules();
    let teams = |of_seat| TeamRules { of_seat, ..PAIRS };
    let leaders = |leaders| TeamRules { leaders, ..PAIRS };
    let shared_turns = |of_seat| TeamRules {
        shared_turns: true,
        ..teams(of_seat)
    };
    let adjacent = "the members of each team must sit in adjacent seats";
    let gap = "teams are numbered from 0 without a gap";
    let two = "a game between teams has at least two";
    let life = "starting life must be positive";
    for (rules, message) in [
        (between(teams([0; 6]), 4, 4), two),
        // Two seats of the same team, though a third seat would have opponents.
        (between(PAIRS, 2, 4), two),
        (between(teams([1, 1, 2, 2, 0, 0]), 4, 4), gap),
        (between(teams([0, 0, 1, 3, 0, 0]), 4, 4), gap),
        (between(teams([0, 0, 1, 9, 0, 0]), 4, 4), gap),
        (between(shared_turns([0, 1, 0, 1, 0, 0]), 4, 4), adjacent),
        (between(shared_turns([0, 1, 1, 0, 0, 0]), 4, 4), adjacent),
        (
            FormatRules {
                starts: StartingPlayer::MiddleOfRandomTeam,
                ..between(teams([0, 1, 0, 1, 0, 0]), 4, 4)
            },
            adjacent,
        ),
        (
            FormatRules {
                starting_life: StartingLife::BySeat([30, 30, 30, 20, 30, 30]),
                ..between(
                    TeamRules {
                        shared_totals: true,
                        ..PAIRS
                    },
                    4,
                    4,
                )
            },
            "a team that shares its life total has one starting life total",
        ),
        (
            between(leaders([true, true, false, false, false, false]), 4, 4),
            "a team has at most one leader",
        ),
        (
            between(leaders([false, false, false, true, false, false]), 3, 4),
            "a leader must always be dealt in",
        ),
        (
            FormatRules {
                starts: StartingPlayer::Seat(Seat::P2),
                ..free
            },
            "a fixed starting seat must always be dealt in",
        ),
        (
            FormatRules {
                starting_life: StartingLife::BySeat([20, 20, 20, 20, 20, 0]),
                ..free
            },
            life,
        ),
        (
            FormatRules { poison: 0, ..free },
            "the poison limit must be positive",
        ),
    ] {
        let refused = std::panic::catch_unwind(|| Format::new(rules)).expect_err("accepted");
        assert_eq!(
            refused.downcast_ref::<&str>(),
            Some(&message),
            "for {rules:?}"
        );
    }
}
