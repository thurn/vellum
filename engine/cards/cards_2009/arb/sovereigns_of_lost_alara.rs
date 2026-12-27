// Generated from the card store by `just card header`: notes go below the end marker.
//! Sovereigns of Lost Alara {4}{W}{U}
//! Creature — Spirit, 4/5
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! Whenever a creature you control attacks alone, you may search your library for an Aura card that
//! could enchant that creature, put it onto the battlefield attached to that creature, then
//! shuffle.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const ALONE: Trigger = Trigger::attacks_alone(Subject::A(creature_you_control()), Players::You);
const AURA: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    could_enchant(&Objects::TriggeredOn),
]);

pub static CARD: CardDef = Printed::SovereignsOfLostAlara
    .abilities(&[
        Ability::exalted(),
        Ability::triggered(&ALONE).effect(&may(
            you(),
            &sequence(&[
                search(you(), AURA, Found::KeepWithoutShuffle),
                put_onto_attached(
                    &onto_battlefield(those()),
                    &Filter::OneOf(&Objects::TriggeredOn),
                ),
                shuffle(you()),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SOVEREIGNS: &str = Card::SovereignsOfLostAlara;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "No Aura is put onto the battlefield once the attacking creature has left",
    )
    .battlefield(P0, &[SOVEREIGNS, Prop::GreenCreature])
    .library(P0, &[Card::Pacifism, Card::Island])
    .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
    .hand(P1, &[Prop::Removal])
    .interaction(&[Card::Pacifism])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.attacks_with(Prop::GreenCreature),
        ME.done_attacking(),
        ME.chooses(DecisionKind::TriggerOrder, SOVEREIGNS),
        THEM.casts(Prop::Removal),
        THEM.targets(Prop::GreenCreature),
        Resolve,
        Resolve,
        ME.yes(),
        Resolve,
        ME.has(Zone::Library, Card::Pacifism, 1),
        ME.has(Zone::Hand, Prop::GreenCreature, 1),
    ])];
}
