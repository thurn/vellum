// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimmering Mirage {1}{U}
//! Instant
//!
//! Target land becomes the basic land type of your choice until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 308584d380b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShimmeringMirage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::BasicLandType,
                    set: true,
                }],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
