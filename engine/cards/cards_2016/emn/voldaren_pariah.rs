// Generated from the card store by `just card header`: notes go below the end marker.
//! Voldaren Pariah {3}{B}{B}
//! Creature — Vampire Horror, 3/3
//!
//! Flying
//! Sacrifice three other creatures: Transform this creature.
//! Madness {B}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
//!
//! Abolisher of Bloodlines
//! Creature — Eldrazi Vampire, 6/5
//!
//! Flying
//! When this creature transforms into Abolisher of Bloodlines, target opponent sacrifices three
//! creatures of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VoldarenPariah,
    PrintedShape::VoldarenPariah,
    &[
        Printed::VoldarenPariah
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::activated(Cost::of_parts(&[CostPart::Chosen(
                    CostAction::Sacrifice,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                        other: true,
                        measure: Measure::Count(3),
                    },
                )]))
                .effect(&transform(this())),
                Ability::madness(),
            ])
            .casting(&[CastingOption::Madness(mana("{B}{B}{B}"))]),
        Printed::AbolisherOfBloodlines
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .target(&TargetSpec::opponent())
            .effect(&sacrifice_chosen(
                target_player(),
                Filter::Types(Types::CREATURE),
                3,
            ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
