// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypsis {1}{U}
//! Instant
//!
//! Target creature you control gains protection from creatures your opponents control until end of
//! turn. Untap it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crypsis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddProtection(Protection::From(&Filter::All(
                    &[creature(), Filter::Whose(&Players::EachOpponent)],
                )))],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
        ]))])
    .card();
