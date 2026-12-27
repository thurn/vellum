//! "When this enters, for each isolation counter on it, exile up to one target creature" counts the
//! counters as its ability is put on the stack, not as it triggered: an effect that puts the
//! permanent onto the battlefield can give it counters, or exile it, before then.

use vellum_card::effect::build::{
    add_counters, cards_in, exile, exile_until_this_leaves, return_to_battlefield, sequence,
    target, those, you,
};
use vellum_card::prelude::{
    Ability, CardDef, CounterKind, Face, Filter, TargetKind, TargetSpec, Trigger, Types, card, mana,
};
use vellum_card::{Effect, Objects};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::decision::DecisionKind;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);

/// "When this enters, for each isolation counter on it, exile up to one target creature until this
/// leaves the battlefield."
static FIELD: CardDef = card(
    "Test Field",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &const { Trigger::enters_counting(CounterKind::Isolation) },
        )
        .target(&TargetSpec::up_to_carried(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&exile_until_this_leaves(target()))])],
);

const BURIED: Objects = cards_in(Zone::Graveyard, &you(), Filter::Types(Types::ENCHANTMENT));
const RETURN: Effect = return_to_battlefield(BURIED);
const ISOLATE: Effect = add_counters(those(), CounterKind::Isolation, 2);

/// {0} sorcery: "Return each enchantment card from your graveyard to the battlefield. Put two
/// isolation counters on it."
static RITE: CardDef = card(
    "Test Rite",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[RETURN, ISOLATE]))])],
);

/// The same, and then: "Exile it."
static LOSS: CardDef = card(
    "Test Loss",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[RETURN, ISOLATE, exile(those())]))])],
);

static CARDS: CardTable = CardTable::new(&[&BEAR, &FIELD, &RITE, &LOSS, &LAND]);

const DECK: &Decklist = &[
    (4, BEAR.name),
    (2, FIELD.name),
    (2, RITE.name),
    (2, LOSS.name),
    (30, LAND.name),
];

/// Three creatures are there to target when `spell` returns the enchantment. Counts the numbers of
/// targets, from none up, that its ability offers.
fn numbers_offered(spell: &CardDef) -> usize {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    for _ in 0..3 {
        g.give(me, BEAR.name, Zone::Battlefield);
    }
    g.give(me, FIELD.name, Zone::Graveyard);
    let spell = g.give(me, spell.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::TargetCount);
    d.len()
}

#[test]
fn counters_put_on_it_after_it_entered_allow_targets() {
    assert_eq!(numbers_offered(&RITE), 3, "none, one or two");
}

/// see CR 608.2h: "the effect uses the object's last known information."
#[test]
fn a_permanent_that_left_at_once_is_counted_as_it_last_was() {
    assert_eq!(numbers_offered(&LOSS), 3, "none, one or two");
}
