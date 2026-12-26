// Generated from the card store by `just card header`: notes go below the end marker.
//! Steadfast Armasaur {3}{W}
//! Creature — Dinosaur, 2/3
//!
//! Vigilance
//! {1}{W}, {T}: This creature deals damage equal to its toughness to target creature blocking or
//! blocked by it.
// End of the generated card header.
// Provisional (unread 3aa432e58249, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteadfastArmasaur
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Either, &this()),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Toughness(Objects::This),
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
