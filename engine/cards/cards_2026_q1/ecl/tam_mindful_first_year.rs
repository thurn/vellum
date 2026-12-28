// Generated from the card store by `just card header`: notes go below the end marker.
//! Tam, Mindful First-Year {1}{G/U}
//! Legendary Creature — Gorgon Wizard, 2/2
//!
//! Each other creature you control has hexproof from each of its colors.
//! {T}: Target creature you control becomes all colors until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TamMindfulFirstYear
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(creature_you_control())),
            condition: None,
            modifications: &[Modification::HexproofFromOwnColors],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::SetColors(Colors::ALL)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
