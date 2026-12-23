// Generated from the card store by `just card header`: notes go below the end marker.
//! Maximum Carnage {4}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Until your next turn, each creature attacks each combat if able and attacks a player other
//! than you if able.
//! II — Add {R}{R}{R}.
//! III — This Saga deals 5 damage to each opponent.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature attacks each combat if able and attacks a player other than you if able."
static ATTACKS_OTHERS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttacksOthersIfAble(permanents(Filter::Types(Types::CREATURE))),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MaximumCarnage
    .abilities(&[
        Ability::chapter(1).effect(&change_rule(&ATTACKS_OTHERS, Duration::UntilYourNextTurn)),
        Ability::chapter(2).effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(3))),
        Ability::chapter(3).effect(&deal_damage_to(each_opponent(), 5)),
    ])
    .card();
