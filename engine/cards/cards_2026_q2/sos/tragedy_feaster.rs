// Generated from the card store by `just card header`: notes go below the end marker.
//! Tragedy Feaster {2}{B}{B}
//! Creature — Demon, 7/6
//!
//! Trample
//! Ward—Discard a card.
//! Infusion — At the beginning of your end step, sacrifice a permanent unless you gained life this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TragedyFeaster
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_then(
            Condition::Not(&you_gained_life_at_least(1)),
            &sacrifice_chosen(you(), Filter::Any, 1),
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Infusion")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FEASTER: &str = Card::TragedyFeaster;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("life gained after the trigger, before it resolves, saves the permanent")
                .at(1, P0, TurnStep::PostcombatMain)
                .interaction(&[Card::Revitalize])
                .battlefield(P0, &[FEASTER, Card::Plains, Card::Plains])
                .hand(P0, &[Card::Revitalize])
                .library(P0, &[Card::Island; 2])
                .actions(&[
                    advance_to(1, TurnStep::End),
                    stack(1),
                    ME.casts(Card::Revitalize),
                    Resolve,
                    Resolve,
                    ME.controls(FEASTER, 1),
                    ME.controls(Card::Plains, 2),
                ]),
        ];
}
