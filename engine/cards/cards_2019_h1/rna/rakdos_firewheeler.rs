// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos Firewheeler {B}{B}{R}{R}
//! Creature — Human Rogue, 4/3
//!
//! When this creature enters, it deals 2 damage to target opponent and 2 damage to up to one target
//! creature or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakdosFirewheeler
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::Players(target_player()), Amount::Fixed(2)),
                (Recipients::Permanents(nth_target(1)), Amount::Fixed(2)),
            ],
        }))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
