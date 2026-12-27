// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadshot Minotaur {3}{R}{G}
//! Creature — Minotaur, 3/4
//!
//! When this creature enters, it deals 3 damage to target creature with flying.
//! Cycling {R/G} ({R/G}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeadshotMinotaur
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::cycling(mana("{R/G}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
