//! "Creature that dealt damage to you this turn" ([`Filter::DealtDamageToYouThisTurn`]), as Spear
//! of Heliod says: combat damage and damage outside combat both count (CR 120.2). Damage to a
//! planeswalker or to another player, and damage that was prevented, do not.

use vellum_card::effect::build::{destroy, target};
use vellum_card::{CostPart, Replacement, TargetSpec, Words};

use super::LAND;
use super::cast::Game;
use crate::facade::card::{Ability, CardDef, Cost, Face, Players, Types};
use crate::facade::filter::{Evaluate as _, Filter};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

/// "{T}: Destroy target creature that dealt damage to you this turn."
static SPEAR: CardDef = vellum_card::definition::card(
    "Test Spear",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
            .targeting(&[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::DealtDamageToYouThisTurn,
            ]))])
            .effect(&destroy(target()))])],
);
/// "Prevent all damage that would be dealt to you."
static CHASM: CardDef = vellum_card::definition::card(
    "Test Chasm",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::prevents_damage_to(
            Players::You,
        ))])],
);
static WALKER: CardDef = vellum_card::definition::card(
    "Test Walker",
    &[Face::EMPTY.types(Types::PLANESWALKER).loyalty(4)],
);
static BEAR: CardDef = vellum_card::definition::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SPEAR, &CHASM, &WALKER, &BEAR]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (1, SPEAR.name),
    (1, CHASM.name),
    (1, WALKER.name),
    (4, BEAR.name),
];

/// A game in which the starting player has the Spear and the other player two Bears.
fn game() -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, SPEAR.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let other = g.give(g.them, BEAR.name, Zone::Battlefield);
    (g, bear, other)
}

/// Deals 2 damage from `source` to `to` and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Recipient, combat: bool) -> u8 {
    let source = g.s.object_ref(source);
    // The test put the permanents onto the battlefield directly.
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, 2, combat).unwrap()
}

/// Whether the permanent dealt damage this turn to the starting player, and to the other player.
fn dealt(g: &Game, slot: Slot) -> (bool, bool) {
    let to = |you| Filter::DealtDamageToYouThisTurn.matches(&g.s, &g.t, slot, you, &Words::NONE);
    (to(g.me), to(g.them))
}

#[test]
fn combat_and_noncombat_damage_to_you_both_count() {
    for combat in [true, false] {
        let (mut g, bear, other) = game();
        assert_eq!(dealt(&g, bear), (false, false));
        let me = Recipient::Player(g.me);
        assert_eq!(deal(&mut g, bear, me, combat), 2);
        assert_eq!(dealt(&g, bear), (true, false), "combat: {combat}");
        assert_eq!(dealt(&g, other), (false, false), "combat: {combat}");
    }
}

#[test]
fn damage_to_another_player_or_a_planeswalker_is_not_dealt_to_you() {
    for combat in [true, false] {
        let (mut g, bear, other) = game();
        let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
        let walker = Recipient::Permanent(g.s.object_ref(walker));
        let them = Recipient::Player(g.them);
        assert_eq!(deal(&mut g, bear, walker, combat), 2);
        assert_eq!(deal(&mut g, other, them, combat), 2);
        assert_eq!(dealt(&g, bear), (false, false), "combat: {combat}");
        assert_eq!(dealt(&g, other), (false, true), "combat: {combat}");
    }
}

#[test]
fn prevented_damage_was_not_dealt() {
    for combat in [true, false] {
        let (mut g, bear, _) = game();
        g.give(g.me, CHASM.name, Zone::Battlefield);
        let me = Recipient::Player(g.me);
        assert_eq!(deal(&mut g, bear, me, combat), 0);
        assert_eq!(dealt(&g, bear), (false, false), "combat: {combat}");
    }
}
