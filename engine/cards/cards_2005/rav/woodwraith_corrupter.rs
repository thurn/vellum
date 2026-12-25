// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodwraith Corrupter {3}{B}{B}{G}
//! Creature — Elemental Horror, 3/6
//!
//! {1}{B}{G}, {T}: Target Forest becomes a 4/4 black and green Elemental Horror creature. It's
//! still a land.
// End of the generated card header.
// Provisional (unread 8f05db5193ab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodwraithCorrupter
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Forest),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                        Modification::SetColors(Colors::BLACK.union(Colors::GREEN)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                        Modification::AddSubtype(Subtype::Horror),
                    ],
                    Duration::Indefinite,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
