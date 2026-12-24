// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmatic Galleon {3}{R}{R}
//! Artifact — Vehicle, 5/5
//!
//! When this Vehicle enters, it deals 5 damage to target creature an opponent controls.
//! Whenever one or more creatures your opponents control are dealt excess noncombat damage, create
//! a Treasure token.
//! Crew 2
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::TREASURE;

const OPPOSING_CREATURE: Filter = Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]);

pub static CARD: CardDef = Printed::MagmaticGalleon
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(OPPOSING_CREATURE))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
        Ability::triggered(&const { Trigger::dealt_excess_noncombat_damage(OPPOSING_CREATURE) })
            .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&TREASURE]);
