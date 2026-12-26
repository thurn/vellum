// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Compass {2}
//! Artifact
//!
//! {1}, {T}: Target land becomes the basic land type of your choice until end of turn.
// End of the generated card header.
// Provisional (unread b8ad540595cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticCompass
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::BasicLandType,
                    set: true,
                }],
                Duration::EndOfTurn,
            ))],
    )
    .card();
