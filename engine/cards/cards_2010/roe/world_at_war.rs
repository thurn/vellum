// Generated from the card store by `just card header`: notes go below the end marker.
//! World at War {3}{R}{R}
//! Sorcery
//!
//! After the second main phase this turn, there's an additional combat phase followed by an
//! additional main phase. At the beginning of that combat, untap all creatures that attacked this
//! turn.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorldAtWar
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::Turn(TurnEffect::PhasesAfterSecondMain(&[
                TurnPhase::Combat,
                TurnPhase::Main,
            ])),
            delay(1),
        ])),
        Ability::triggered(&Trigger::beginning_of_that_combat()).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AttackedThisTurn,
            ])),
        )),
        Ability::rebound(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "World at War cast before combat untaps the attacker for a combat after the second main phase",
    )
    .hand(P0, &[Card::WorldAtWar])
    .battlefield(
        P0,
        &[
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Prop::GreenCreature,
        ],
    )
    .library(P0, &[Card::Island; 6])
    .library(P1, &[Card::Island; 6])
    .actions(&[
        ME.casts(Card::WorldAtWar),
        Resolve,
        ME.has(Zone::Exile, Card::WorldAtWar, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(Prop::GreenCreature),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
        ME.tapped(Prop::GreenCreature, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        Resolve,
        ME.tapped(Prop::GreenCreature, 0),
        ME.passes(),
        ME.attacks_with(Prop::GreenCreature),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(16),
    ])];
}
