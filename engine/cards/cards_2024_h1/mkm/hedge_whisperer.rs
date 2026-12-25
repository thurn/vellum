// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedge Whisperer {G}
//! Creature — Elf Druid Detective, 0/3
//!
//! You may choose not to untap this creature during your untap step.
//! {3}{G}, {T}, Collect evidence 4: Target land you control becomes a 5/5 green Plant Boar creature
//! with haste for as long as this creature remains tapped. It's still a land. Activate only as a
//! sorcery. (To collect evidence 4, exile cards with total mana value 4 or greater from your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HedgeWhisperer
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(
            mana("{3}{G}"),
            &[CostPart::TAP, CostPart::collect_evidence(4)],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::SetColors(Colors::GREEN),
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Plant),
                    Modification::AddSubtype(Subtype::Boar),
                ],
                Duration::WhileSource(SourceBound::TAPPED),
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::WhileSource(SourceBound::TAPPED),
            ),
        ])),
    ])
    .card();
