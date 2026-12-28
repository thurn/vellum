// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambush Commander {3}{G}{G}
//! Creature — Elf, 2/2
//!
//! Forests you control are 1/1 green Elf creatures that are still lands.
//! {1}{G}, Sacrifice an Elf: Target creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbushCommander
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Elf),
                Modification::SetColors(Colors::GREEN),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
        }),
        Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Elf))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
