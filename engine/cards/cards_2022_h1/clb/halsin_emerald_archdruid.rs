// Generated from the card store by `just card header`: notes go below the end marker.
//! Halsin, Emerald Archdruid {3}{G}
//! Legendary Creature — Elf Druid, 2/4
//!
//! {1}: Until end of turn, target token you control becomes a green Bear creature with base power
//! and toughness 4/4 in addition to its other colors and types.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::HalsinEmeraldArchdruid
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Whose(&Players::You), Filter::Token]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddColors(Colors::GREEN),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Bear),
                ],
                Duration::EndOfTurn,
            )),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
