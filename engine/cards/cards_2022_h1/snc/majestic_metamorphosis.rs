// Generated from the card store by `just card header`: notes go below the end marker.
//! Majestic Metamorphosis {2}{U}
//! Instant
//!
//! Until end of turn, target artifact or creature becomes a 4/4 Angel artifact creature and gains
//! flying.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MajesticMetamorphosis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Angel),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
