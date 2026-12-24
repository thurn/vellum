// Generated from the card store by `just card header`: notes go below the end marker.
//! Runescale Stormbrood {3}{R}
//! Creature — Dragon, 2/4
//!
//! Flying
//! Whenever you cast a noncreature spell or a Dragon spell, this creature gets +2/+0 until end of
//! turn.
//!
//! Chilling Screech {1}{U}
//! Instant — Omen
//!
//! Counter target spell with mana value 2 or less. (Then shuffle this card into its owner's
//! library.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RunescaleStormbrood,
    PrintedShape::RunescaleStormbrood,
    &[
        Printed::RunescaleStormbrood
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::casts(
                you(),
                Filter::AnyOf(&[noncreature(), Filter::Subtype(Subtype::Dragon)]),
            ))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ))]),
        Printed::ChillingScreech.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(2)),
            ))
            .effect(&counter(target()))]),
    ],
);
