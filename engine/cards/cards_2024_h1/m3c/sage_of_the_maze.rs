// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of the Maze {2}{G}
//! Creature — Elf Wizard, 1/3
//!
//! {T}: Add two mana in any combination of colors.
//! {T}: Until end of turn, target land you control becomes an X/X Citizen creature with haste in
//! addition to its other types, where X is twice the number of Gates you control. Activate only as
//! a sorcery.
//! Tap an untapped Gate you control: Untap this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SageOfTheMaze
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                2,
            )],
        ),
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(
                        &Amount::Times(
                            2,
                            &Amount::Count(&permanents(Filter::All(&[
                                Filter::Subtype(Subtype::Gate),
                                Filter::Whose(&Players::You),
                            ]))),
                        ),
                        &Amount::Times(
                            2,
                            &Amount::Count(&permanents(Filter::All(&[
                                Filter::Subtype(Subtype::Gate),
                                Filter::Whose(&Players::You),
                            ]))),
                        ),
                    ),
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Citizen),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Gate),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .effect(&Effect::Untap(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
