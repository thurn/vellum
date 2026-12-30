// Generated from the card store by `just card header`: notes go below the end marker.
//! Second Guess {1}{U}
//! Instant
//!
//! Counter target spell that's the second spell cast this turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecondGuess
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, nth_cast_this_turn(2)))
        .effect(&counter(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUESS: &str = Card::SecondGuess;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The Bolt was the second spell cast. The creature was the first, Fork the third, and
        // Fork's copy was not cast, so the Bolt is the only target.
        Scenario::new("Second Guess finds the second spell among later ones and a copy")
            .interaction(&[BOLT, Card::Fork])
            .battlefield(P0, &[Card::Island, Card::Island])
            .hand(P0, &[GUESS])
            .battlefield(
                P1,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P1, &[Prop::FlashCreature, BOLT, Card::Fork])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Prop::FlashCreature),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                THEM.casts(Card::Fork),
                Resolve,
                THEM.targets_player(ME),
                stack(3),
                ME.casts(GUESS),
                Resolve,
                THEM.has(Zone::Graveyard, BOLT, 1),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.controls(Prop::FlashCreature, 1),
                ME.life(17),
            ]),
    ];
}
