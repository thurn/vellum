// Generated from the card store by `just card header`: notes go below the end marker.
//! Reasonable Doubt {1}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {2}.
//! Suspect up to one target creature. (A suspected creature has menace and can't block.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReasonableDoubt
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::spell(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{2}")),
            Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                nth_target(1),
            ))),
        ]))])
    .card();
