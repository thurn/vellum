// Generated from the card store by `just card header`: notes go below the end marker.
//! General Kudro of Drannith {1}{W}{B}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Other Humans you control get +1/+1.
//! Whenever General Kudro or another Human you control enters, exile target card from an opponent's
//! graveyard.
//! {2}, Sacrifice two Humans: Destroy target creature with power 4 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GeneralKudroOfDrannith
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Human),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ))
            .effect(&exile(target())),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice_n(Filter::Subtype(Subtype::Human), 2)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(4)]),
        ))
        .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
