// Generated from the card store by `just card header`: notes go below the end marker.
//! TARDIS {2}
//! Artifact — Vehicle, 2/4
//!
//! Flying
//! Whenever this Vehicle attacks, if you control a Time Lord, the next spell you cast this turn has
//! cascade and you may planeswalk.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Tardis
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::TimeLord),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                Effect::Keyword(&KeywordEffect::NextSpell(
                    NextSpellEffect::NextSpellCascade(Filter::Any),
                )),
                Effect::Keyword(&KeywordEffect::MayPlaneswalk(Players::You)),
            ])),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
