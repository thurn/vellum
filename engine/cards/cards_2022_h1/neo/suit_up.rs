// Generated from the card store by `just card header`: notes go below the end marker.
//! Suit Up {2}{U}
//! Instant
//!
//! Until end of turn, target creature or Vehicle becomes an artifact creature with base power and
//! toughness 4/5.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 722d346a395b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuitUp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(5)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();
