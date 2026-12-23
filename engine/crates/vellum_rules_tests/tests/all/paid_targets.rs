//! A target a spell has only if it was kicked ([`TargetSpec::if_paid`], see CR 702.33g), with
//! test-only cards.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{BEAR, Game, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::Zone as Place;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const KICKED: Castings = Castings::only(0);

const KICKER: CastingOption = CastingOption::Kicker {
    cost: ManaCost::generic(1),
    min_x: 0,
    parts: &[],
};

/// {1} Sorcery. "Kicker {1}" "You gain 1 life. If this spell was kicked, destroy target
/// creature."
static MERCY: CardDef = card(
    "Test Mercy",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::SORCERY)
        .casting(&[KICKER])
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature().if_paid(CastingKind::Kicker))
            .effect(&sequence(&[
                gain_life(you(), 1),
                if_then(Condition::Paid(CastingKind::Kicker), &destroy(target())),
            ]))])],
);

/// {1} Sorcery. "Kicker {1}" "Tap target creature. If this spell was kicked, destroy another
/// target creature."
static PAIR: CardDef = card(
    "Test Pair",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::SORCERY)
        .casting(&[KICKER])
        .abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::creature(),
                TargetSpec::creature()
                    .distinct()
                    .if_paid(CastingKind::Kicker),
            ])
            .effect(&sequence(&[
                Effect::Tap(target()),
                if_then(
                    Condition::Paid(CastingKind::Kicker),
                    &destroy(nth_target(1)),
                ),
            ]))])],
);

/// An enchantment: "Spells you cast that target a creature cost {1} less to cast."
static DISCOUNT: CardDef = card(
    "Test Discount",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(permanents(creature())),
                only: false,
            },
            SpellCost::Less(1),
        ))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &MERCY, &PAIR, &DISCOUNT]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (8, BEAR.name),
    (4, MERCY.name),
    (4, PAIR.name),
    (4, DISCOUNT.name),
];

/// A game in which the player to act has `lands` lands.
fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Place::Battlefield);
    }
    g
}

fn kicked(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: KICKED,
    }
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    index_of(&g.current(), opt).is_some()
}

#[test]
fn an_unkicked_spell_asks_for_no_target_and_has_none() {
    let mut g = game(2);
    let bears = [BEAR.name; 2].map(|name| g.give(g.them, name, Place::Battlefield));
    let mercy = g.give(g.me, MERCY.name, Place::Hand);
    g.pick(cast(mercy));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(g.s.stack()[0].targets.as_slice().is_empty());
    g.pass_both();
    assert_eq!(g.s.object(mercy).zone(), Place::Graveyard);
    for bear in bears {
        assert_eq!(g.s.object(bear).zone(), Place::Battlefield);
    }
}

#[test]
fn a_kicked_spell_chooses_the_target() {
    let mut g = game(2);
    let [kept, destroyed] = [BEAR.name; 2].map(|name| g.give(g.them, name, Place::Battlefield));
    // A creature of the caster's too, so that the choice is not between two alike.
    g.give(g.me, BEAR.name, Place::Battlefield);
    let mercy = g.give(g.me, MERCY.name, Place::Hand);
    g.pick(kicked(mercy));
    assert_eq!(g.current().kind, DecisionKind::Target);
    let offered = g.current();
    // The opponent's two creatures are interchangeable, so one of them stands for both.
    let chosen = [kept, destroyed]
        .into_iter()
        .find(|&slot| {
            (0..offered.len())
                .any(|i| offered.candidates.object(crate::facade::Choice::at(i)) == Some(slot))
        })
        .expect("a creature of the opponent's is offered");
    g.pick_object(chosen);
    g.pass_both();
    assert_eq!(g.s.object(chosen).zone(), Place::Graveyard);
}

#[test]
fn with_no_legal_target_the_spell_is_cast_only_unkicked() {
    let mut g = game(2);
    let mercy = g.give(g.me, MERCY.name, Place::Hand);
    assert!(offers(&mut g, cast(mercy)));
    assert!(!offers(&mut g, kicked(mercy)));
}

#[test]
fn another_target_is_needed_only_when_kicked() {
    let mut g = game(2);
    let bear = g.give(g.them, BEAR.name, Place::Battlefield);
    let pair = g.give(g.me, PAIR.name, Place::Hand);
    // One creature is enough for "target creature", not for "another target creature" too.
    assert!(offers(&mut g, cast(pair)));
    assert!(!offers(&mut g, kicked(pair)));
    g.pick(cast(pair));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(bear);
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.stack()[0].targets.as_slice().len(), 1);
}

#[test]
fn a_discount_for_targets_does_not_pay_for_a_spell_with_none() {
    // With no land, only a target could make the {1} spell free, and unkicked it has none.
    let mut g = game(0);
    g.give(g.me, DISCOUNT.name, Place::Battlefield);
    g.give(g.them, BEAR.name, Place::Battlefield);
    let mercy = g.give(g.me, MERCY.name, Place::Hand);
    assert!(!offers(&mut g, cast(mercy)));

    // One land pays the {1}, and pays {1} and the kicker's {1} less the discount.
    let mut g = game(1);
    g.give(g.me, DISCOUNT.name, Place::Battlefield);
    g.give(g.them, BEAR.name, Place::Battlefield);
    let mercy = g.give(g.me, MERCY.name, Place::Hand);
    assert!(offers(&mut g, cast(mercy)));
    assert!(offers(&mut g, kicked(mercy)));
}
