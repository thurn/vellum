// Generated from the card store by `just card header`: notes go below the end marker.
//! Balduvian Frostwaker {2}{U}
//! Creature — Human Wizard, 1/1
//!
//! {U}, {T}: Target snow land becomes a 2/2 blue Elemental creature with flying. It's still a land.
// End of the generated card header.
// Provisional (unread 177f4c70ad0f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalduvianFrostwaker
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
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
                        Modification::SetColors(Colors::BLUE),
                        Modification::AddKeywords(Keywords::FLYING),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::Indefinite,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::Indefinite,
                ),
            ]))],
    )
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
