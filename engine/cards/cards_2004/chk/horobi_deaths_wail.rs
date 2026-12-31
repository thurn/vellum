// Generated from the card store by `just card header`: notes go below the end marker.
//! Horobi, Death's Wail {2}{B}{B}
//! Legendary Creature — Spirit, 4/4
//!
//! Flying
//! Whenever a creature becomes the target of a spell or ability, destroy that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorobiDeathsWail
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::BecomesTarget,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&destroy(that_card()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Animate Dead returns Horobi, and Horobi's ability does not destroy it")
                .interaction(&[Card::AnimateDead])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::Swamp, Card::Swamp])
                .hand(P0, &[Card::AnimateDead])
                .graveyard(P0, &[Card::HorobiDeathsWail])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::AnimateDead),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::HorobiDeathsWail,
                        count: 1,
                    }),
                ]),
        ];
}
