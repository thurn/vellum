// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Loamspeaker {1}{G}
//! Creature — Elf Druid, 1/3
//!
//! {T}: Add one mana of any color.
//! {T}: Target land you control becomes a 3/3 Elemental creature with haste until end of turn. It's
//! still a land. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarLoamspeaker
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                        Modification::AddKeywords(Keywords::HASTE),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
