// Generated from the card store by `just card header`: notes go below the end marker.
//! Triumphant Chomp {R}
//! Sorcery
//!
//! Triumphant Chomp deals damage to target creature equal to 2 or the greatest power among
//! Dinosaurs you control, whichever is greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREATEST_DINOSAUR_POWER: Amount = Amount::Greatest(
    Stat::Power,
    &permanents(Filter::All(&[Filter::Subtype(Subtype::Dinosaur), yours()])),
);

pub static CARD: CardDef = Printed::TriumphantChomp
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::If {
                condition: &Condition::Compare(
                    GREATEST_DINOSAUR_POWER,
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ),
                then: &GREATEST_DINOSAUR_POWER,
                otherwise: &Amount::Fixed(2),
            },
        })])
    .card();
