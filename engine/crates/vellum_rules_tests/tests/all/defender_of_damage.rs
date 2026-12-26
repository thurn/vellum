//! "Whenever this creature deals combat damage to a player or planeswalker, destroy target artifact
//! defending player controls": the player the creature attacks, whoever is dealt the damage
//! ([CR 508.5]): "the defending player it's referring to is the player that creature is attacking".
//!
//! [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085

use vellum_card::effect::build::{destroy, target};
use vellum_card::prelude::{
    Ability, CardDef, Face, Filter, Players, TargetSpec, Trigger, Types, card, this,
};
use vellum_card::{CounterKind, Replacement};

use super::LAND;
use super::attack_keywords::Game;
use crate::Other as _;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist};

/// A 2/2 with the trigger.
static RAIDER: CardDef = card(
    "Test Raider",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::triggered(
            &Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER,
        )
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::DefendingPlayer),
        ])))
        .effect(&destroy(target()))])],
);
/// "All damage that would be dealt to your opponents is dealt to this planeswalker instead."
static MARTYR: CardDef = card(
    "Test Martyr",
    &[Face::EMPTY
        .types(Types::PLANESWALKER)
        .loyalty(5)
        .abilities(&[Ability::replacing(&Replacement::redirects_damage(
            Players::EachOpponent,
            this(),
        ))])],
);
static BAUBLE: CardDef = card("Test Bauble", &[Face::EMPTY.types(Types::ARTIFACT)]);

static CARDS: CardTable = CardTable::new(&[&LAND, &RAIDER, &MARTYR, &BAUBLE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, RAIDER.name),
    (4, MARTYR.name),
    (4, BAUBLE.name),
];

/// The damage goes to a planeswalker of the attacking player, who then controls what was dealt it.
/// Only the player attacked has an artifact the ability can target.
#[test]
fn redirected_damage_still_finds_the_player_attacked() {
    let mut g = Game::of(&CARDS, DECK);
    let (me, them) = (g.me, g.me.other());
    let raider = g.put(me, RAIDER.name);
    let martyr = g.put(me, MARTYR.name);
    let walker = g.s.current(g.s.object_ref(martyr)).unwrap();
    (g.s.add_counters(walker, CounterKind::Loyalty, 5, false)).unwrap();
    let mine = g.put(me, BAUBLE.name);
    let theirs = g.put(them, BAUBLE.name);
    let life = g.s.player(them).life();
    assert_eq!(g.attack(&[raider]), 0);
    while g.s.object(theirs).zone() == Zone::Battlefield {
        let d = g.decide();
        assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
        g.choose(&d, crate::facade::Opt::Pass);
    }
    assert_eq!(g.s.player(them).life(), life);
    assert_eq!(g.s.counters_of(martyr, CounterKind::Loyalty), 3);
    assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(mine).zone(), Zone::Battlefield);
}
