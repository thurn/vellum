// Generated from the card store by `just card header`: notes go below the end marker.
//! Taigam, Master Opportunist {1}{U}
//! Legendary Creature — Human Monk, 2/2
//!
//! Flurry — Whenever you cast your second spell each turn, copy it, then exile the spell you cast
//! with four time counters on it. If it doesn't have suspend, it gains suspend. (At the beginning
//! of its owner's upkeep, they remove a time counter. When the last is removed, they may play it
//! without paying its mana cost. If it's a creature, it has haste.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaigamMasterOpportunist
    .abilities(&[Ability::triggered(
        &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        copy_spell_keeping_targets(Objects::TriggeredOn),
        exile(Objects::TriggeredOn),
        add_counters(those(), CounterKind::Time, 4),
        Effect::Keyword(&KeywordEffect::GainSuspend(those())),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Flurry")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AKOUM: &str = Card::AkoumWarrior;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Akoum Teeth is played from the suspend that Taigam gave Akoum Warrior")
                .interaction(&[AKOUM])
                .battlefield(
                    P0,
                    &[
                        Card::TaigamMasterOpportunist,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::Ornithopter, AKOUM])
                .library(P0, &[Card::Island; 10])
                .library(P1, &[Card::Island; 10])
                .actions(&[
                    ME.casts(Card::Ornithopter),
                    ME.casts(AKOUM),
                    Resolve,
                    Resolve,
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(5, TurnStep::Upkeep),
                    Resolve,
                    advance_to(5, TurnStep::PrecombatMain),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(7, TurnStep::Upkeep),
                    Resolve,
                    advance_to(7, TurnStep::PrecombatMain),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(9, TurnStep::Upkeep),
                    Resolve,
                    Resolve,
                    ME.chooses(DecisionKind::CastOffer, "Akoum Teeth"),
                    ME.controls("Akoum Teeth", 1),
                ]),
        ];
}
