// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of Gondor {3}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each creature you control.
//! When a legendary creature you control enters, if there is no monarch, you become the monarch.
//! Equip {4}. This ability costs {3} less to activate if you're the monarch.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MONARCH_REDUCTION: ActivationReduction = ActivationReduction {
    mana: mana("{3}"),
    condition: Condition::Holds(Players::You, PlayerDesignation::Monarch),
};
static YOUR_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));
const LEGEND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CrownOfGondor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&YOUR_CREATURES),
                &Amount::Count(&YOUR_CREATURES),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&LEGEND_ENTERS)
            .only_if(&Condition::NoMonarch)
            .effect(&become_monarch(you())),
        Ability::equip(mana("{4}")).costs_less_mana_if(&MONARCH_REDUCTION),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
