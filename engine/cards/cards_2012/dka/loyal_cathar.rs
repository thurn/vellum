// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Cathar {W}{W}
//! Creature — Human Soldier, 2/2
//!
//! Vigilance
//! When this creature dies, return it to the battlefield transformed under your control at the
//! beginning of the next end step.
//!
//! Unhallowed Cathar
//! Creature — Zombie Soldier, 2/1
//!
//! This creature can't block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LoyalCathar,
    PrintedShape::LoyalCathar,
    &[
        Printed::LoyalCathar
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::triggered(&Trigger::DIES)
                    .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                    .effect(&return_transformed_under(carried_object(), you())),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
        Printed::UnhallowedCathar.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        })]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
