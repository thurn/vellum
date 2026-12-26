//! "Whenever one or more loyalty counters are removed from this planeswalker" as creatures attack
//! it. The ruling of 2019-05-03 on Chandra, Fire Artisan: "If multiple creatures deal combat damage
//! to Chandra at the same time, those counters are all removed at once, and her first ability
//! triggers only once." It is tested here and not by a scenario that `XMage` and Forge play, because
//! both of them remove the counters of each attacker's damage apart and trigger once for each.

use super::Game;
use crate::facade::card::{Ability, CardDef, Face, Trigger, Types};
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt};
use vellum_card::{Amount, Effect, Players, Subject};
use vellum_kernel::format::Format;

static BEAR: CardDef = vellum_card::definition::card(
    "Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Whenever one or more loyalty counters are removed from this planeswalker, you gain 10 plus that
/// much life", so that two triggers gain more than one does.
static WALKER: CardDef = vellum_card::definition::card(
    "Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        has_mana_cost: true,
        abilities: &[Ability::triggered(
            &const { Trigger::counters_removed(CounterKind::Loyalty, Subject::This) },
        )
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Plus(10, &Amount::Carried),
        })],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&BEAR, &WALKER, &crate::LAND]);
const DECK: &Decklist = &[(2, "Bear"), (1, "Walker"), (37, "Test Land")];

/// Two attackers deal 4 damage to a planeswalker with loyalty 3, whose controller gains 13 life: the
/// ability triggers once, for the counters there were to remove, though the planeswalker is gone.
#[test]
fn combat_damage_of_two_attackers_removes_loyalty_once() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut g = Game::with_table(t, 3);
    let (a, d) = (g.attacker, g.defender());
    let bears = [g.put(a, "Bear"), g.put(a, "Bear")];
    let walker = g.put(d, "Walker");
    g.pass_to_combat();
    for bear in bears {
        g.pick(DecisionKind::Attacker, Opt::attack(bear));
        g.pick(DecisionKind::AttackTarget, Opt::Defender(Some(walker)));
    }
    g.finish_combat();
    assert_eq!(g.life(d), 20 + 13);
    assert_eq!(g.s.object(walker).zone(), Zone::Graveyard);
}
