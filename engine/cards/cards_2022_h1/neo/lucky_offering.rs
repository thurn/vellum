// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucky Offering {W}
//! Sorcery
//!
//! Destroy target artifact with mana value 3 or less. You gain 3 life.
// End of the generated card header.
// Phase draft 3195643acd05: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuckyOffering
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most(3)]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
