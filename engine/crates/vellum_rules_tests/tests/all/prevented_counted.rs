//! "If a source would deal damage to equipped creature, prevent X of that damage, where X is the
//! number of creatures you control" ([`vellum_card::Rewrite::PreventCounted`]): how much of each
//! damage is prevented as creatures come and go and as the permanents change controllers.

use vellum_card::effect::build::{creature as a_creature, permanents, yours};
use vellum_card::phrases::damage_times;
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, DamageMatch, Face, Filter, Governed, ManaCost, Objects, Players,
    Recipients, Replacement, RuleChange, Types, When,
};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static TO_HOST: DamageMatch = DamageMatch {
    to: Some(Recipients::Permanents(Objects::AttachedTo)),
    ..DamageMatch::ANY
};
static SHIELD: CardDef = card(
    "Test Counting Shield",
    &[FREE.types(Types::ARTIFACT).abilities(&[Ability::replacing(
        &Replacement::prevents_counted_damage(
            &TO_HOST,
            &Amount::Count(&permanents(Filter::All(&[a_creature(), yours()]))),
        ),
    )])],
);
static BEAST: CardDef = card(
    "Test Beast",
    &[FREE.types(Types::CREATURE).power_toughness(2, 30)],
);
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&damage_times(&DamageMatch::ANY, 2))])],
);
static UNPREVENTABLE: CardDef = card(
    "Test Unpreventable Damage",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SHIELD, &BEAST, &DOUBLER, &UNPREVENTABLE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, SHIELD.name),
    (6, BEAST.name),
    (1, DOUBLER.name),
    (1, UNPREVENTABLE.name),
];

/// A game in which `me` controls a creature with the shield attached, and `them` another creature.
fn equipped() -> (Game, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let host = g.give(g.me, BEAST.name, Zone::Battlefield);
    let shield = g.give(g.me, SHIELD.name, Zone::Battlefield);
    g.s.board().attach(shield, host);
    let theirs = g.give(g.them, BEAST.name, Zone::Battlefield);
    (g, [host, shield, theirs])
}

/// Deals `amount` noncombat damage from `source` to `to`, and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Slot, amount: u8) -> u8 {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let to = Recipient::Permanent(g.s.object_ref(to));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

#[test]
fn each_damage_is_less_by_the_creatures_its_controller_has_then() {
    let (mut g, [host, _, theirs]) = equipped();
    assert_eq!(deal(&mut g, theirs, host, 5), 4);
    assert_eq!(deal(&mut g, theirs, host, 5), 4, "nothing is used up");
    let other = g.give(g.me, BEAST.name, Zone::Battlefield);
    g.give(g.them, BEAST.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, theirs, host, 5), 3);
    assert_eq!(deal(&mut g, theirs, host, 2), 0);
    assert_eq!(deal(&mut g, host, host, 5), 3, "from any source");
    assert_eq!(deal(&mut g, theirs, other, 5), 5, "to another creature");
}

/// A shield attached to another player's creature counts the creatures of its own controller, and
/// with none it prevents nothing.
#[test]
fn the_shields_controller_counts_and_not_the_creatures() {
    let (mut g, [host, shield, theirs]) = equipped();
    g.give(g.me, BEAST.name, Zone::Battlefield);
    g.give(g.me, BEAST.name, Zone::Battlefield);
    g.s.board().attach(shield, theirs);
    assert_eq!(deal(&mut g, host, theirs, 5), 2);

    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let shield = g.give(g.me, SHIELD.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAST.name, Zone::Battlefield);
    g.s.board().attach(shield, theirs);
    assert_eq!(deal(&mut g, theirs, theirs, 5), 5);
}

#[test]
fn two_shields_each_prevent_their_count() {
    let (mut g, [host, _, theirs]) = equipped();
    let second = g.give(g.me, SHIELD.name, Zone::Battlefield);
    g.s.board().attach(second, host);
    assert_eq!(deal(&mut g, theirs, host, 5), 3);
}

/// Offered first, the prevention applies before the multiplier: 3 is 2 and then 4.
#[test]
fn the_count_is_ordered_with_a_multiplier_and_skipped_where_nothing_can_be_prevented() {
    let (mut g, [host, _, theirs]) = equipped();
    g.give(g.them, DOUBLER.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, theirs, host, 3), 4);
    g.give(g.them, UNPREVENTABLE.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, theirs, host, 3), 6);
}
