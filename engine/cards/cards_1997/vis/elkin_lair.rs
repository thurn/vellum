// Generated from the card store by `just card header`: notes go below the end marker.
//! Elkin Lair {3}{R}
//! World Enchantment
//!
//! At the beginning of each player's upkeep, that player exiles a card at random from their hand.
//! The player may play that card this turn. At the beginning of the next end step, if the player
//! hasn't played the card, they put it into their graveyard.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElkinLair
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                choose_at_random(hand_of(&Players::ThatPlayer)),
                exile(those()),
                permit_cast(
                    that_player(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
                delay_with(1, those()),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&put_into_graveyard(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LAIR: &str = Card::ElkinLair;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "the player in upkeep may play the exiled card, and loses it if they don't",
    )
    .interaction(&[Card::LightningBolt])
    .battlefield(P0, &[LAIR])
    .battlefield(P1, &[Card::Mountain])
    .hand(P1, &[Card::LightningBolt])
    .library(P0, &[Card::Swamp; 3])
    .library(P1, &[Card::Swamp; 3])
    .actions(&[
        advance_to(2, TurnStep::Upkeep),
        Resolve,
        ME.has(Zone::Exile, Card::LightningBolt, 0),
        THEM.has(Zone::Exile, Card::LightningBolt, 1),
        advance_to(3, TurnStep::Upkeep),
        THEM.has(Zone::Graveyard, Card::LightningBolt, 1),
    ])];
}
