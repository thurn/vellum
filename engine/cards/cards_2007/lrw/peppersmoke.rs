// Generated from the card store by `just card header`: notes go below the end marker.
//! Peppersmoke {B}
//! Kindred Instant — Faerie
//!
//! Target creature gets -1/-1 until end of turn. If you control a Faerie, draw a card.
// End of the generated card header.
// Provisional (unread 80267b107a0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Peppersmoke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Faerie),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();
