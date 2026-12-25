// Generated from the card store by `just card header`: notes go below the end marker.
//! Impolite Entrance {R}
//! Sorcery
//!
//! Target creature gains trample and haste until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread dfb5b9f01644, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpoliteEntrance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::TRAMPLE.union(Keywords::HASTE),
                )],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
