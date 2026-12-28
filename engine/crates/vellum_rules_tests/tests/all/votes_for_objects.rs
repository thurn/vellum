//! "Starting with you, each player votes for a [permanent]. Exile each permanent with the most votes or
//! tied for most votes." ([`ChoiceEffect::VoteForOne`]): who votes when, for what, and what is exiled
//! ([CR 701.38a](https://yawgatog.com/resources/magic-rules/#R70138a)).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);
static ELK: CardDef = card(
    "Test Elk",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(3, 3)],
);
static SOLDIER: CardDef = card(
    "Test Soldier",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);

const THEIR_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

/// "{0}: Starting with you, each player votes for a creature you don't control. Exile each permanent
/// with the most votes or tied for most votes."
static JUDGE: CardDef = card(
    "Test Judge",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::vote_for_one(permanents(THEIR_CREATURES)),
            exile(those()),
        ]))])],
);

/// "{0}: Each opponent creates three soldiers."
static MUSTER: CardDef = card(
    "Test Muster",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&create_tokens(
            Players::EachOpponent,
            &SOLDIER,
            3,
        ))])],
)
.creating(&[&SOLDIER]);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &ELK, &JUDGE, &MUSTER, &SOLDIER]);
const DECK: &[(u8, &str)] = &[
    (20, LAND.name),
    (3, BEAR.name),
    (3, ELK.name),
    (2, JUDGE.name),
    (2, MUSTER.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    g
}

fn activate(g: &mut Game, slot: Slot) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
}

/// How many creatures `g.them` controls.
fn their_creatures(g: &Game) -> u64 {
    let theirs = (g.s.permanents().slots()).filter(|slot| {
        g.s.controller(slot) == g.them
            && ![LAND.name, JUDGE.name, MUSTER.name].contains(&g.s.definition_name(&g.t, slot))
    });
    g.s.count_objects(theirs)
}

#[test]
fn a_split_vote_exiles_both_and_a_shared_one_exiles_one() {
    for shared in [false, true] {
        let mut g = game();
        let judge = g.give(g.me, JUDGE.name, Zone::Battlefield);
        let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
        let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
        let elk = g.give(g.them, ELK.name, Zone::Battlefield);
        activate(&mut g, judge);
        let first = g.current();
        assert_eq!(
            (first.kind, first.player),
            (DecisionKind::ChooseObject, g.me)
        );
        assert_eq!(first.len(), 2, "no creature of the controller's: {first:?}");
        g.pick_object(bear);
        // The other player votes for one of their own, which the controller doesn't control.
        assert_eq!(g.current().player, g.them);
        assert_eq!(g.current().len(), 2);
        g.pick_object(if shared { bear } else { elk });
        assert_eq!(g.s.object(bear).zone(), Zone::Exile);
        let spared = if shared {
            Zone::Battlefield
        } else {
            Zone::Exile
        };
        assert_eq!(g.s.object(elk).zone(), spared);
        assert_eq!(g.s.object(mine).zone(), Zone::Battlefield);
    }
}

/// Three tokens that are alike are one answer until one has a vote. The next player adds to its votes or
/// votes for a twin.
#[test]
fn a_twin_of_the_token_voted_for_is_another_vote() {
    let mut left = Vec::new();
    for answer in [0, 1] {
        let mut g = game();
        let judge = g.give(g.me, JUDGE.name, Zone::Battlefield);
        let muster = g.give(g.me, MUSTER.name, Zone::Battlefield);
        activate(&mut g, muster);
        assert_eq!(their_creatures(&g), 3);
        activate(&mut g, judge);
        let d = g.current();
        assert_eq!(d.player, g.them, "the first vote had one answer: {d:?}");
        assert_eq!(d.len(), 2, "the token voted for, or a twin: {d:?}");
        g.choose(Choice(answer));
        left.push(their_creatures(&g));
    }
    left.sort_unstable();
    assert_eq!(left, [1, 2]);
}

#[test]
fn nobody_votes_where_there_is_nothing_to_vote_for() {
    let mut g = game();
    let judge = g.give(g.me, JUDGE.name, Zone::Battlefield);
    let mine = g.give(g.me, BEAR.name, Zone::Battlefield);
    activate(&mut g, judge);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.object(mine).zone(), Zone::Battlefield);
}
