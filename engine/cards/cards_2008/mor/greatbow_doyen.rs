// Generated from the card store by `just card header`: notes go below the end marker.
//! Greatbow Doyen {4}{G}
//! Creature — Elf Archer, 2/4
//!
//! Other Archer creatures you control get +1/+1.
//! Whenever an Archer you control deals damage to a creature, that Archer deals that much damage to
//! that creature's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARCHER: Filter = Filter::All(&[Filter::Subtype(Subtype::Archer), yours()]);
static DAMAGES: Trigger = Trigger::deals_damage(
    vellum_card::Subject::A(ARCHER),
    vellum_card::Dealing::Any,
    vellum_card::DealtTo::Permanent(&creature()),
);

pub static CARD: CardDef = Printed::GreatbowDoyen
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Archer),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&DAMAGES).effect(&damage_from(
            that_source(),
            &Recipients::Players(controller_of(that_card())),
            Amount::Carried,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
