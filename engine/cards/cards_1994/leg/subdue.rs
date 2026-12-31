// Generated from the card store by `just card header`: notes go below the end marker.
//! Subdue {G}
//! Instant
//!
//! Prevent all combat damage that would be dealt by target creature this turn. That creature gets
//! +0/+X until end of turn, where X is its mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Subdue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::By,
                true,
            ),
            modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Fixed(0),
                    &Amount::ManaValue(target()),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
