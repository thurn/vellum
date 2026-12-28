//! Activated abilities that work while their object is a spell on the stack (see CR 113.6b), shown
//! with test spells that have Lightning Storm's ability and one like it for the caster alone.

use vellum_card::definition::card;
use vellum_card::effect::build::{add_counters, gain_life, sequence, this, you};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, CounterKind, Effect, Face, Filter, ObjectAbility,
    Types,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const LANDS: Filter = Filter::Types(Types::LAND);

/// "You gain 1 life for each charge counter on this spell." and the ability `$pumps`.
macro_rules! spell {
    ($name:expr, $pumps:expr $(,)?) => {
        card(
            $name,
            &[Face {
                types: Types::INSTANT,
                abilities: &[
                    Ability::spell().effect(&Effect::GainLife {
                        player: you(),
                        amount: Amount::Counters(this(), CounterKind::Charge),
                    }),
                    $pumps,
                ],
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        )
    };
}

const PUMP: Effect = sequence(&[add_counters(this(), CounterKind::Charge, 2)]);

/// "Discard a land card: Put two charge counters on this spell. Any player may activate this
/// ability but only if this spell is on the stack."
static SHARED: CardDef = spell!(
    "Test Shared Storm",
    Ability::activated(Cost::of_parts(&[CostPart::discard(LANDS)]))
        .on_the_stack()
        .any_player()
        .effect(&PUMP),
);

/// The same, but only for its controller, as an ability is that says nothing of who activates it.
static OWN: CardDef = spell!(
    "Test Own Storm",
    Ability::activated(Cost::of_parts(&[CostPart::discard(LANDS)]))
        .on_the_stack()
        .effect(&PUMP),
);

/// "Split second. You gain 1 life."
static SPLIT: CardDef = card(
    "Test Split Second",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::split_second(),
            Ability::spell().effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SHARED, &OWN, &SPLIT]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, SHARED.name),
    (4, OWN.name),
    (4, SPLIT.name),
];

fn ability(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(1),
    }
}

/// A game where `me` and the next player have only this many land cards in hand.
fn game(mine: usize, theirs: usize) -> (Game, Seat, Seat) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    for (player, lands) in [(me, mine), (them, theirs)] {
        for _ in 0..lands {
            g.give(player, LAND.name, Zone::Hand);
        }
    }
    (g, me, them)
}

/// Whether `player`, who has priority now, is offered the ability of the spell in `slot`.
fn offered(g: &mut Game, player: Seat, slot: Slot) -> bool {
    let d = g.current();
    assert_eq!((d.player, d.kind), (player, DecisionKind::Priority));
    index_of(&d, ability(slot)).is_some()
}

#[test]
fn each_player_with_a_land_card_is_offered_the_ability_of_a_spell() {
    for lands in [0, 1] {
        let (mut g, me, them) = game(lands, 1);
        let spell = g.give(me, SHARED.name, Zone::Hand);
        assert!(!offered(&mut g, me, spell), "not from the hand");
        g.pick(cast(spell));
        assert_eq!(g.s.object(spell).zone(), Zone::Stack);
        assert_eq!(offered(&mut g, me, spell), lands == 1, "the caster");
        if lands == 1 {
            g.pick(Opt::Pass);
        }
        // With nothing but a pass to choose, the caster is not asked.
        assert_eq!(g.decide().player, them);
        assert!(offered(&mut g, them, spell), "the other player");
        g.pick(ability(spell));
        assert_eq!(g.s.stack().last().expect("the ability").controller(), them);
        g.pass_both();
        assert_eq!(g.s.counters_of(spell, CounterKind::Charge), 2);
    }
}

#[test]
fn an_ability_that_names_no_one_is_the_controllers() {
    let (mut g, me, them) = game(1, 1);
    let spell = g.give(me, OWN.name, Zone::Hand);
    g.pick(cast(spell));
    assert!(offered(&mut g, me, spell));
    g.pick(Opt::Pass);
    let d = g.current();
    assert!(d.player != them || index_of(&d, ability(spell)).is_none());
}

#[test]
fn two_spells_of_one_card_are_two_candidates() {
    let (mut g, me, _) = game(1, 0);
    let first = g.give(me, SHARED.name, Zone::Hand);
    // Alike cards in a hand are one candidate, so each is there alone as it is cast.
    g.pick(cast(first));
    let second = g.give(me, SHARED.name, Zone::Hand);
    g.pick(cast(second));
    assert!(offered(&mut g, me, first));
    assert!(offered(&mut g, me, second));
    let life = g.s.player(me).life();
    g.pick(ability(first));
    g.pass_both();
    assert_eq!(g.s.counters_of(first, CounterKind::Charge), 2);
    assert_eq!(g.s.counters_of(second, CounterKind::Charge), 0);
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    assert_eq!(
        g.s.player(me).life(),
        life + 2,
        "the counters are read as it resolves"
    );
    assert_eq!(
        g.s.counters_of(first, CounterKind::Charge),
        0,
        "and are gone with the spell"
    );
}

#[test]
fn split_second_stops_the_ability_of_a_spell_below_it() {
    let (mut g, me, _) = game(1, 1);
    let spell = g.give(me, SHARED.name, Zone::Hand);
    let split = g.give(me, SPLIT.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(cast(split));
    assert_eq!(g.s.stack().len(), 2);
    let d = g.current();
    assert!(index_of(&d, ability(spell)).is_none());
}
