// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Frontier
//! Land
//!
//! {T}: Add {C}.
//! {T}: Target land you control becomes the basic land type of your choice until end of turn.
// End of the generated card header.
// Provisional (unread 0c7f9c255763, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstableFrontier
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::BasicLandType,
                    set: true,
                }],
                Duration::EndOfTurn,
            )),
    ])
    .card();
