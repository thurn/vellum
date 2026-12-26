// Generated from the card store by `just card header`: notes go below the end marker.
//! Biolume Egg {2}{U}
//! Creature — Serpent Egg, 0/4
//!
//! Defender
//! When this creature enters, scry 2.
//! When you sacrifice this creature, return it to the battlefield transformed under its owner's
//! control at the beginning of the next end step.
//!
//! Biolume Serpent
//! Creature — Serpent, 4/4
//!
//! Sacrifice two Islands: This creature can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = card_with_shape(
    Card::BiolumeEgg,
    PrintedShape::BiolumeEgg,
    &[
        Printed::BiolumeEgg
            .keywords(Keywords::DEFENDER)
            .abilities(&[
                when_enters(&scry(you(), 2)),
                Ability::triggered(&Trigger::sacrifices(Players::You, Subject::This))
                    .effect(&delay_with(2, Objects::TriggeredOnIn(Zone::Graveyard))),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                    .effect(&return_transformed(carried_object())),
            ]),
        Printed::BiolumeSerpent.abilities(&[Ability::activated(Cost::part(
            &CostPart::sacrifice_n(Filter::Subtype(Subtype::Island), 2),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
