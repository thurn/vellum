//! Mana of the colors in a player's commander's color identity (see CR 903.4f): what Command
//! Tower and Arcane Signet make.

use crate::COMMANDER_FORMAT;
use crate::SPELL_A;
use crate::facade::card::{
    Ability, CardDef, Castings, Colors, Cost, Face, FaceIx, ManaCost, Supertypes, Types,
};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, TurnStep, apply, next,
};
use vellum_card::Term;
use vellum_kernel::table::TableError;

/// "{T}: Add one mana of any color in your commander's color identity."
static IDENTITY_LAND: CardDef = vellum_card::card(
    "Test Identity Land",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::mana_of(Cost::TAP, &[Term::commander_identity(1)])],
        ..Face::EMPTY
    }],
);

/// A legendary creature costing {1}{W}.
static COMMANDER: CardDef = vellum_card::card(
    "Test Identity Commander",
    &[Face {
        supertypes: Supertypes::LEGENDARY,
        types: Types::CREATURE,
        cost: ManaCost::new(1, [1, 0, 0, 0, 0, 0]),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "As you create your deck, circle two of the colors below." and "{T}: Add one mana of either of
/// the circled colors."
static MARKED_LAND: CardDef = vellum_card::card(
    "Test Marked Land",
    &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::deck_colors(2),
            Ability::mana_of(Cost::TAP, &[Term::deck_colors(1)]),
        ],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&IDENTITY_LAND, &MARKED_LAND, &SPELL_A, &COMMANDER]);

const LIBRARY: &Decklist = &[(50, "Test Identity Land"), (49, "Test Spell A")];
const LEADER: &Decklist = &[(1, "Test Identity Commander")];

/// A Commander game of as many seats as `identities` has entries, seat `i`'s commander having
/// the color identity `identities[i]`, with the first seat holding priority in its first main
/// phase.
fn commander_game(identities: &[Colors]) -> (GameTable, State<Large>) {
    commander_game_of(LIBRARY, identities)
}

/// [`commander_game`], in which every seat plays `library`.
fn commander_game_of(library: &Decklist, identities: &[Colors]) -> (GameTable, State<Large>) {
    let seats = identities.len();
    let t = GameTable::with_commanders(
        COMMANDER_FORMAT,
        &CARDS,
        &vec![library; seats],
        &vec![LEADER; seats],
        identities,
    )
    .unwrap();
    let mut s = State::<Large>::deal(&t, 11, Profile::EXACT).unwrap();
    while decide(&t, &mut s).kind != DecisionKind::Priority {
        // Play first, and keep.
        apply(&mut s, &t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    (t, s)
}

fn decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    match next(s, t, &mut Scratch::new(), &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

/// Gives `player` priority in their precombat main phase with two untapped identity lands
/// from their library, and answers whether they may cast their {1}{W} commander. Only the
/// first two seats cast: a seat past the second can't yet record a mana ability's controller.
fn may_cast_commander(t: &GameTable, s: &mut State<Large>, player: Seat) -> bool {
    may_cast_commander_with(t, s, player, IDENTITY_LAND.name)
}

/// [`may_cast_commander`] with two lands of the decklist entry `entry`.
fn may_cast_commander_with(t: &GameTable, s: &mut State<Large>, player: Seat, entry: &str) -> bool {
    let mut board = s.board();
    board.set_active(player);
    board.set_step(TurnStep::PrecombatMain);
    board.set_priority(player);
    for _ in 0..2 {
        let land = *s
            .library(player)
            .iter()
            .find(|&&slot| s.entry_name(t, slot) == entry)
            .expect("a land left in the library");
        s.move_object(&mut Sink::off(), land, Zone::Battlefield, Place::Top)
            .unwrap();
    }
    let commanders: Vec<_> = crate::fixture_slots(s.commanders_of(player)).collect();
    let cast = Opt::Cast {
        slot: commanders[0],
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };
    let d = decide(t, s);
    d.kind == DecisionKind::Priority
        && (0..d.len()).any(|i| d.candidates.option(Choice(i as u16)) == Some(cast))
}

/// Two identity lands pay {1}{W} for a player whose commander is white, and not for one whose
/// commander is blue or colorless: each land makes one mana of a color in its controller's
/// commander's identity, and none outside it.
fn identity_lands_make_their_controllers_colors(seats: usize) {
    let mut identities = vec![Colors::RED; seats];
    identities[0] = Colors::WHITE;
    identities[1] = Colors::BLUE;
    let (t, mut s) = commander_game(&identities);
    assert_eq!(t.commander_identity(Seat::P0), Colors::WHITE.0);
    assert_eq!(t.commander_identity(Seat::P1), Colors::BLUE.0);
    assert!(may_cast_commander(&t, &mut s, Seat::P0));
    assert!(!may_cast_commander(&t, &mut s, Seat::P1));
    s.check_invariants(&t).unwrap();

    // If your commander has no colors in its color identity, the land produces no mana.
    let mut identities = vec![Colors::WHITE; seats];
    identities[0] = Colors::NONE;
    let (t, mut s) = commander_game(&identities);
    assert_eq!(t.commander_identity(Seat::P0), 0);
    assert!(!may_cast_commander(&t, &mut s, Seat::P0));
}

#[test]
fn commander_identity_mana_is_the_controllers_commanders_colors() {
    for seats in [4, 6] {
        identity_lands_make_their_controllers_colors(seats);
    }
}

/// A seat with no entry in the identities given to the table has an empty identity.
#[test]
fn a_seat_past_the_identities_has_none() {
    let t = GameTable::with_commanders(
        COMMANDER_FORMAT,
        &CARDS,
        &[LIBRARY; 3],
        &[LEADER; 3],
        &[Colors::WHITE],
    )
    .unwrap();
    assert_eq!(t.commander_identity(Seat::P0), Colors::WHITE.0);
    assert_eq!(t.commander_identity(Seat::P1), 0);
    assert_eq!(t.commander_identity(Seat::P2), 0);
}

/// CR 730.2c: "As a subgame of a Commander game starts, each player moves their commander
/// from the main-game command zone (if it's there) to the subgame command zone."
#[test]
fn a_subgame_starts_with_each_commander_in_its_command_zone() {
    let (_, s) = commander_game(&[Colors::NONE; 4]);
    let inner = s.deal_subgame(COMMANDER_FORMAT).unwrap();
    for player in s.players().in_seat_order() {
        let commanders = inner.commanders_of(player);
        assert_eq!(commanders, s.commanders_of(player));
        assert_eq!(commanders.count(), 1);
        assert!(commanders.all(|slot| inner.object(slot).zone() == Zone::Command));
    }
}

/// Two copies of a card in one deck keep their own marks (CR 207.5), through every zone they pass.
#[test]
fn marked_colors_belong_to_each_copy_and_outlast_zone_changes() {
    const DECK: &Decklist = &[
        (25, "Test Marked Land [WU]"),
        (25, "Test Marked Land [RB]"),
        (49, "Test Spell A"),
    ];
    for (entry, casts) in [
        ("Test Marked Land [WU]", true),
        ("Test Marked Land [BR]", false),
    ] {
        let (t, mut s) = commander_game_of(DECK, &[Colors::WHITE; 4]);
        assert_eq!(t.unmarked_card(), None);
        assert_eq!(may_cast_commander_with(&t, &mut s, Seat::P0, entry), casts);
        let lands: Vec<_> = s.battlefield().to_vec();
        for zone in [Zone::Graveyard, Zone::Hand, Zone::Exile, Zone::Battlefield] {
            for &land in &lands {
                s.move_object(&mut Sink::off(), land, zone, Place::Top)
                    .unwrap();
                assert_eq!(s.entry_name(&t, land), entry);
                assert_eq!(
                    s.deck_colors(&t, land),
                    t.marked_colors(
                        t.index_named::<crate::facade::ids::LargeCardIx>(entry)
                            .unwrap()
                    )
                );
                assert_eq!(s.copiable(land).colors(&t), Colors::NONE);
            }
        }
        // The next decision derives the characteristics that the moves made out of date.
        decide(&t, &mut s);
        s.check_invariants(&t).unwrap();
    }
}

/// An entry marks as many colors as its card asks for, or none: a deck that is not finished,
/// whose land makes no mana.
#[test]
fn an_entry_marks_as_many_colors_as_its_card_asks_for() {
    let table = |entry: &'static str| {
        GameTable::with_commanders(
            COMMANDER_FORMAT,
            &CARDS,
            &[&[(99, entry)], LIBRARY],
            &[LEADER; 2],
            &[Colors::WHITE; 2],
        )
    };
    for entry in [
        "Test Marked Land [W]",
        "Test Marked Land [WUB]",
        "Test Spell A [WU]",
    ] {
        let refused = table(entry).unwrap_err();
        assert!(matches!(refused, TableError::DeckColors { .. }), "{entry}");
    }
    let repeated = table("Test Marked Land [WW]").unwrap_err();
    assert!(matches!(repeated, TableError::UnknownCard(_)));
    let unmarked = table("Test Marked Land").unwrap();
    assert_eq!(unmarked.unmarked_card(), Some("Test Marked Land"));
}
