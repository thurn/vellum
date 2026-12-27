// Generated from the card store by `just card header`: notes go below the end marker.
//! Necroskitter {1}{B}{B}
//! Creature — Elemental, 1/4
//!
//! Wither (This deals damage to creatures in the form of -1/-1 counters.)
//! Whenever a creature an opponent controls with a -1/-1 counter on it dies, you may return that
//! card to the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
        with_counter(CounterKind::MinusOne),
    ])),
);

pub static CARD: CardDef = Printed::Necroskitter
    .keywords(Keywords::WITHER)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &put_onto_battlefield(&onto_battlefield_under(
            Objects::TriggeredOnIn(Zone::Graveyard),
            you(),
        )),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SKITTER: &str = Card::Necroskitter;
    const LIONS: &str = Card::SavannahLions;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Necroskitter takes the creature its wither damage killed")
                .interaction(&[LIONS])
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[SKITTER])
                .battlefield(P1, &[LIONS])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(SKITTER),
                    THEM.chooses(DecisionKind::Blocker, LIONS),
                    advance_to(1, TurnStep::CombatDamage),
                    Resolve,
                    ME.yes(),
                    ME.controls(LIONS, 1),
                    THEM.has(Zone::Graveyard, LIONS, 0),
                ]),
        ];
}
