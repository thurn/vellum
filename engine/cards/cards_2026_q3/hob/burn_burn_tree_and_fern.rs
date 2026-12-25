// Generated from the card store by `just card header`: notes go below the end marker.
//! Burn, Burn, Tree and Fern {3}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — This Saga deals 6 damage to target creature an opponent controls.
//! II — Destroy target artifact an opponent controls.
//! III, IV — Add {R}.
// End of the generated card header.
// Provisional (unread 3b8da08e5f56, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurnBurnTreeAndFern
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            }),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::chapters::<3, 4>().effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Fixed(1),
        )),
    ])
    .card();
