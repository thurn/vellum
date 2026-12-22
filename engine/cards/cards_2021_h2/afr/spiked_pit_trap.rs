// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiked Pit Trap {1}
//! Artifact
//!
//! Flash
//! {5}, {T}, Sacrifice this artifact: Choose target creature, then roll a d20.
//! 1—9 | This artifact deals 5 damage to that creature.
//! 10—20 | This artifact deals 5 damage to that creature. Create a Treasure token.
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::TREASURE;

const DAMAGE: Effect = Effect::DealDamage {
    to: Recipients::Permanents(target()),
    amount: Amount::Fixed(5),
};

pub static CARD: CardDef = Printed::SpikedPitTrap
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::roll_d(
                20,
                &[
                    row(1, 9, &[DAMAGE]),
                    row(10, 20, &[DAMAGE, create_tokens(you(), &TREASURE, 1)]),
                ],
            )),
    ])
    .card()
    .creating(&[&TREASURE]);
