// Generated from the card store by `just card header`: notes go below the end marker.
//! Awakener Druid {2}{G}
//! Creature — Human Druid, 1/1
//!
//! When this creature enters, target Forest becomes a 4/5 green Treefolk creature for as long as
//! this creature remains on the battlefield. It's still a land.
// End of the generated card header.
// Provisional (unread c3370f3d4e47, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AwakenerDruid
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Forest),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(5)),
                    Modification::SetColors(Colors::GREEN),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Treefolk),
                ],
                Duration::WhileSource(SourceBound::REMAINS),
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::WhileSource(SourceBound::REMAINS),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
