// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of Obsession {4}{R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's draw step, that player draws two additional cards.
//! At the beginning of enchanted player's end step, that player discards their hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfObsession
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::Enchanted))
            .effect(&draw(that_player(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::Enchanted))
            .effect(&discard_cards(hand_of(&Players::ThatPlayer))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfObsession;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "the enchanted player draws three and discards their hand at end of turn",
            )
            .hand(P0, &[CURSE, Card::Island])
            .battlefield(P0, &[Card::Mountain; 5])
            .library(P0, &[Card::Island; 2])
            .library(P1, &[Card::Forest; 6])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::Draw),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Hand, 3),
                advance_to(2, TurnStep::End),
                Resolve,
                THEM.has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Hand, 1),
            ]),
        ];
}
