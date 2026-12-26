// Generated from the card store by `just card header`: notes go below the end marker.
//! The Blackstaff of Waterdeep {U}
//! Legendary Artifact
//!
//! You may choose not to untap The Blackstaff of Waterdeep during your untap step.
//! Animate Walking Statue — {1}{U}, {T}: Another target nontoken artifact you control becomes a 4/4
//! artifact creature for as long as The Blackstaff of Waterdeep remains tapped. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheBlackstaffOfWaterdeep
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Not(&Filter::Token),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::WhileSource(SourceBound::TAPPED),
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Animate Walking Statue")])
    .card();
