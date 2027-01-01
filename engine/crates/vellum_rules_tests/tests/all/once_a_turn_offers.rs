//! "Once each turn, you may pay {0} rather than pay the mana cost for a spell you cast with mana value
//! X or less, where X is the number of time counters on this enchantment.", on two test-only
//! enchantments: a spell uses up the offer of the one its caster chooses.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

static OFFER: CardDef = card(
    "Test Offer",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AlternativeCost {
                spells: Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp: Comparison::AtMost,
                    value: StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Time)),
                },
                from: None,
                cost: Some(ManaCost::NONE),
                parts: &[],
                nth: None,
                own_turn: false,
                once_each_turn: true,
            },
            when: When::AsUsual,
        })])],
);

/// {3} sorcery: "As an additional cost to cast this spell, sacrifice an enchantment. You gain 1
/// life."
static TITHE: CardDef = card(
    "Test Tithe",
    &[Face::EMPTY
        .cost(ManaCost::generic(3))
        .types(Types::SORCERY)
        .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::ENCHANTMENT))])
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &OFFER, &TITHE]);

/// The cast the open decision offers, which is free, as the player has no mana.
fn free_cast(g: &mut Game) -> Option<Opt> {
    (g.current().candidates.options()).find(|o| matches!(o, Opt::Cast { .. }))
}

fn offer(g: &mut Game, counters: u8) -> Slot {
    let slot = g.give(g.me, OFFER.name, Zone::Battlefield);
    let object = g.s.current(g.s.object_ref(slot)).unwrap();
    let _added = (g.s.add_counters(object, CounterKind::Time, counters, false)).unwrap();
    slot
}

/// Casts one spell for free with offers of three and four counters, for the one `used` says and
/// sacrificing the one `sacrificed` says, and returns whether a second spell may then be cast for free.
fn second_is_free(used: usize, sacrificed: usize) -> bool {
    let deck = &[(30, LAND.name), (2, OFFER.name), (2, TITHE.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let offers = [offer(&mut g, 3), offer(&mut g, 4)];
    let spells = [(); 2].map(|()| g.give(g.me, TITHE.name, Zone::Hand));
    let first = free_cast(&mut g).expect("a free cast");
    g.pick(first);
    let asked = g.current();
    assert_eq!(asked.kind, DecisionKind::ChooseObject);
    assert_eq!(asked.prompt.purpose, Purpose::OfferToUse);
    assert_eq!(asked.len(), 2);
    g.pick_object(offers[used]);
    assert_eq!(g.current().prompt.purpose, Purpose::Sacrifice);
    g.pick_object(offers[sacrificed]);
    g.pass_both();
    let resolved = |&&slot: &&Slot| g.s.object(slot).zone() == Zone::Graveyard;
    assert_eq!(spells.iter().filter(resolved).count(), 1);
    let next = g.current();
    assert_eq!((next.kind, next.player), (DecisionKind::Priority, g.me));
    assert_eq!(g.s.turn().active(), g.me);
    free_cast(&mut g).is_some()
}

/// The ruling of 2022-10-14 on One with the Multiverse: "you will need to track which enchantment's
/// permission you are using to cast a spell this way". Either one may be used, and it is used up
/// though it is then sacrificed to pay for the spell. The other still offers a spell.
#[test]
fn an_offer_is_used_up_before_its_permanent_is_sacrificed() {
    assert!(second_is_free(0, 0));
    assert!(second_is_free(1, 1));
}

/// Sacrificing the other enchantment leaves the one whose offer is used.
#[test]
fn a_used_offer_stays_used_as_the_other_permanent_is_sacrificed() {
    assert!(!second_is_free(0, 1));
    assert!(!second_is_free(1, 0));
}

/// An enchantment with too few counters for the spell is not one to choose, so nothing is asked.
#[test]
fn an_offer_too_small_for_the_spell_is_not_asked_about() {
    let deck = &[(30, LAND.name), (2, OFFER.name), (2, TITHE.name)];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let _small = offer(&mut g, 2);
    let _large = offer(&mut g, 3);
    let _spells = [(); 2].map(|()| g.give(g.me, TITHE.name, Zone::Hand));
    let first = free_cast(&mut g).expect("a free cast");
    g.pick(first);
    assert_eq!(g.current().prompt.purpose, Purpose::Sacrifice);
}
