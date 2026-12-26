// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleansing Nova {3}{W}{W}
//! Sorcery
//!
//! Choose one —
//! • Destroy all creatures.
//! • Destroy all artifacts and enchantments.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleansingNova
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&destroy(permanents(creature())), &[]),
        Mode::new(
            &destroy(permanents(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]))),
            &[],
        ),
    ]))])
    .card();
