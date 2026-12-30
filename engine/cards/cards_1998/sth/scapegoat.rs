// Generated from the card store by `just card header`: notes go below the end marker.
//! Scapegoat {W}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Return any number of target creatures you control to their owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scapegoat
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
