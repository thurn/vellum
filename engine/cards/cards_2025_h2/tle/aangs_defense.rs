// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang's Defense {W}
//! Instant
//!
//! Target blocking creature you control gets +2/+2 until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 6e751649f0d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AangsDefense
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Blocking,
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
