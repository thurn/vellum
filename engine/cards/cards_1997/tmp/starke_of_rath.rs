// Generated from the card store by `just card header`: notes go below the end marker.
//! Starke of Rath {1}{R}{R}
//! Legendary Creature — Human Rogue, 2/2
//!
//! {T}: Destroy target artifact or creature. That permanent's controller gains control of Starke.
//! (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarkeOfRath
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            modify(
                this(),
                &[Modification::ControlBy(&const { controller_of(target()) })],
                Duration::Indefinite,
            ),
        ]))])
    .card();
