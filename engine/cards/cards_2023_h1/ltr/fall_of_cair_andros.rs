// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall of Cair Andros {2}{R}
//! Enchantment
//!
//! Whenever a creature an opponent controls is dealt excess noncombat damage, amass Orcs X, where X
//! is that excess damage. (Put X +1/+1 counters on an Army you control. It's also an Orc. If you
//! don't control an Army, create a 0/0 black Orc Army creature token first.)
//! {7}{R}: This enchantment deals 7 damage to target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ORC_ARMY, ORCS};

const OPPONENT_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);
const EXCESS_TRIGGER: Trigger =
    Trigger::a_creature_dealt_excess_noncombat_damage(OPPONENT_CREATURE);

pub static CARD: CardDef = Printed::FallOfCairAndros
    .abilities(&[
        Ability::triggered(&EXCESS_TRIGGER).effect(&Effect::Amass {
            player: Players::You,
            army: ORCS,
            count: Amount::Carried,
        }),
        Ability::activated(Cost::mana(mana("{7}{R}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(7),
            }),
    ])
    .card()
    .creating(&[&ORC_ARMY]);
