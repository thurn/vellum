// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Conjurer {1}{U}
//! Creature — Human Wizard, 0/2
//!
//! {T}: Target snow land becomes a 2/2 creature until end of turn. It's still a land.
// End of the generated card header.
// Provisional (unread 9e3d7761a947, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalduvianConjurer
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::SNOW),
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                    Modification::AddTypes(Types::CREATURE),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
