//! Madness that a rule change gives cards, for their mana cost (CR 702.35a), where the mana cost is
//! {0} or there is none. Tested with test-only cards, since no real card given madness has such a
//! cost.

use vellum_card::effect::build::{discard_cards, hand_of, you};
use vellum_card::{Ability, CardDef, CastingKind, Face, Filter, RuleChange, Types, mana};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::decision::Opt;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Profile};

static GIVER: CardDef = vellum_card::definition::card(
    "Test Madness Giver",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::cards_have_madness(
            Filter::Types(Types::CREATURE),
        ))])],
);
static FREE: CardDef = vellum_card::definition::card(
    "Test Free Creature",
    &[Face {
        cost: mana("{0}"),
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);
static UNPAYABLE: CardDef = vellum_card::definition::card(
    "Test Creature With No Mana Cost",
    &[Face {
        types: Types::CREATURE,
        has_mana_cost: false,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);
/// "Discard your hand."
static DUMP: CardDef = vellum_card::definition::card(
    "Test Discard Hand",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&discard_cards(hand_of(&you())))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &GIVER, &FREE, &UNPAYABLE, &DUMP]);
const DECK: &Decklist = &[
    (12, LAND.name),
    (2, GIVER.name),
    (2, FREE.name),
    (2, UNPAYABLE.name),
    (2, DUMP.name),
];

/// Has the player with the giver discard `card`, and resolves the spell that says so.
fn discarded(card: &'static str) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let dump = g.give(g.me, DUMP.name, Zone::Hand);
    let slot = g.give(g.me, card, Zone::Hand);
    g.pick(cast(dump));
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Exile);
    assert_eq!(g.s.stack().len(), 1, "the madness trigger, once");
    g.pass_both();
    (g, slot)
}

#[test]
fn a_mana_cost_of_nothing_is_a_madness_cost_of_nothing() {
    let (mut g, slot) = discarded(FREE.name);
    assert_eq!(g.current().kind, DecisionKind::YesNo);
    g.pick(Opt::Yes);
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    assert!(g.s.paid(slot, CastingKind::Madness));
}

/// CR 118.6: "Some objects have no mana cost. This represents an unpayable cost."
#[test]
fn a_card_with_no_mana_cost_has_a_madness_cost_nobody_can_pay() {
    let (mut g, slot) = discarded(UNPAYABLE.name);
    assert_ne!(g.current().kind, DecisionKind::YesNo);
    assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
}
