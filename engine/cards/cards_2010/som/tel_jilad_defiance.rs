// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Defiance {1}{G}
//! Instant
//!
//! Target creature gains protection from artifacts until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread d76cc971c759, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladDefiance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddProtection(Protection::From(
                    &Filter::Types(Types::ARTIFACT),
                ))],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
