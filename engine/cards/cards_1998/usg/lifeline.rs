// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifeline {5}
//! Artifact
//!
//! Whenever a creature dies, if another creature is on the battlefield, return the first card to
//! the battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::Lifeline
    .abilities(&[
        Ability::triggered(&Trigger::of(TriggerEvent::Dies, Subject::A(creature())))
            // The creature that died is in a graveyard, so any creature here is another one.
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(creature())),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A creature that dies beside another returns at the next end step")
                .battlefield(
                    P0,
                    &[Card::Lifeline, Card::Plains, Card::Plains, Prop::Vanilla],
                )
                .interaction(&[Card::LightningBolt])
                .hand(P1, &[Card::LightningBolt])
                .battlefield(P1, &[Card::Mountain, Prop::GreenCreature])
                .actions(&[
                    THEM.casts(Card::LightningBolt),
                    THEM.chooses(DecisionKind::Target, Prop::Vanilla),
                    Resolve,
                    ME.controls(Prop::Vanilla, 0),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                ]),
        ];
}
