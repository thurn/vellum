// Generated from the card store by `just card header`: notes go below the end marker.
//! Consecrated by Blood {2}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2 and has flying and "Sacrifice two other creatures: Regenerate this
//! creature." (The next time the creature would be destroyed this turn, instead tap it, remove it
//! from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 549dfc7ad559, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ConsecratedByBlood
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Sacrifice,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
            other: true,
            measure: Measure::Count(2),
        },
    )]))
    .effect(&regenerate(this()))])
    .card();
