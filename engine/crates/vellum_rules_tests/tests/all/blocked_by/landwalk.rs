//! Creatures that can block creatures with landwalk abilities "as though they didn't have those
//! abilities" ([`Governed::BlockDespiteLandwalk`]): the keywords, and landwalk of a kind of land with
//! no keyword of its own (CR 702.14a). What else keeps a creature from being blocked still does.

use vellum_card::{
    Ability, BlockedBy, CardDef, Filter, Governed, Keywords, Objects, Players, RuleChange, Subtype,
    Subtypes, Supertypes, Types, When,
};
use vellum_kernel::format::Format;

use crate::LAND;
use crate::events::{BEAR, put};
use crate::facade::combat::can_block;
use crate::facade::ids::Seat;
use crate::facade::state::TurnStep;
use crate::facade::{CardTable, GameTable, Profile, Scratch, State};
use vellum_card::Face;

const fn cant_be_blocked_beside(filter: &'static Filter) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::BlockedBy {
            attackers: Objects::This,
            by: BlockedBy::DefendingPlayerControls(filter),
        },
        when: When::AsUsual,
    }
}

const NONBASIC_LAND: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
]);

/// "Nonbasic landwalk".
static NONBASIC_LANDWALK: RuleChange = cant_be_blocked_beside(&NONBASIC_LAND);
/// "Can't be blocked as long as defending player controls an artifact": no landwalk.
static PAST_ARTIFACTS: RuleChange = cant_be_blocked_beside(&Filter::Types(Types::ARTIFACT));

const BODY: Face = Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2);

static ISLANDWALKER: CardDef =
    vellum_card::card("Test Islandwalker", &[BODY.keywords(Keywords::ISLANDWALK)]);
static FLYING_ISLANDWALKER: CardDef = vellum_card::card(
    "Test Flying Islandwalker",
    &[BODY.keywords(Keywords::ISLANDWALK.union(Keywords::FLYING))],
);
static PATHFINDER: CardDef = vellum_card::card(
    "Test Pathfinder",
    &[BODY.abilities(&[Ability::rule_change(&NONBASIC_LANDWALK)])],
);
static SABOTEUR: CardDef = vellum_card::card(
    "Test Saboteur",
    &[BODY.abilities(&[Ability::rule_change(&PAST_ARTIFACTS)])],
);

/// "This creature can block creatures with landwalk abilities as though they didn't have those
/// abilities."
static TRACKER: CardDef = vellum_card::card(
    "Test Tracker",
    &[BODY.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlockDespiteLandwalk(Objects::This),
        when: When::AsUsual,
    })])],
);

static ISLE: CardDef = vellum_card::card(
    "Test Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Island]))],
);
static RELIC: CardDef = vellum_card::card("Test Relic", &[Face::EMPTY.types(Types::ARTIFACT)]);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &ISLANDWALKER,
    &FLYING_ISLANDWALKER,
    &PATHFINDER,
    &SABOTEUR,
    &TRACKER,
    &ISLE,
    &RELIC,
]);

#[test]
fn it_blocks_through_every_landwalk_and_nothing_else() {
    let deck = [
        (1, "Test Bear"),
        (1, "Test Islandwalker"),
        (1, "Test Flying Islandwalker"),
        (1, "Test Pathfinder"),
        (1, "Test Saboteur"),
        (1, "Test Tracker"),
        (1, "Test Isle"),
        (1, "Test Relic"),
        (9, "Test Land"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [&deck, &deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::DeclareBlockers);
    let mut x = Scratch::new();
    let attackers = [
        "Test Islandwalker",
        "Test Flying Islandwalker",
        "Test Pathfinder",
        "Test Saboteur",
    ]
    .map(|name| put(&t, &mut s, &mut x, Seat::P0, name));
    let bear = put(&t, &mut s, &mut x, Seat::P1, "Test Bear");
    let tracker = put(&t, &mut s, &mut x, Seat::P1, "Test Tracker");
    // An Island that isn't basic, so each landwalk applies.
    put(&t, &mut s, &mut x, Seat::P1, "Test Isle");
    put(&t, &mut s, &mut x, Seat::P1, "Test Relic");
    for attacker in attackers {
        s.declare_attacker(s.permanent_at(attacker).unwrap(), Seat::P1);
        assert!(!can_block(&s, &t, bear, attacker));
    }
    let blocks = attackers.map(|attacker| can_block(&s, &t, tracker, attacker));
    assert_eq!(blocks, [true, false, true, false]);
}
