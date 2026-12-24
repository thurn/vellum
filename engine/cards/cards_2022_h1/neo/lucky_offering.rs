// Generated from the card store by `just card header`: notes go below the end marker.
//! Lucky Offering {W}
//! Sorcery
//!
//! Destroy target artifact with mana value 3 or less. You gain 3 life.
// End of the generated card header.
// Provisional (unread 3195643acd05, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LuckyOffering
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most(3)]),
        ))
        .effect(&sequence(&[destroy(target()), gain_life(you(), 3)]))])
    .card();
