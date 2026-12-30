// Generated from the card store by `just card header`: notes go below the end marker.
//! Reviving Vapors {2}{W}{U}
//! Instant
//!
//! Reveal the top three cards of your library and put one of them into your hand. You gain life
//! equal to that card's mana value. Put all other cards revealed this way into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The three cards revealed.
const THEM: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::RevivingVapors
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::You, 3)),
        choose(you(), THEM, Prompt::new(Purpose::Choose).most(1)),
        return_to_hand(those()),
        Effect::GainLife {
            player: you(),
            amount: Amount::ManaValue(those()),
        },
        put_into_graveyard(THEM),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VAPORS: &str = Card::RevivingVapors;

    pub const SCENARIOS: &[Scenario] = &[
        // The Sambar's mana value is 2. The two Islands revealed with it go to the graveyard.
        Scenario::new("Reviving Vapors keeps one revealed card and gains its mana value")
            .hand(P0, &[VAPORS])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Island, Card::Island],
            )
            .library(
                P0,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Swamp],
            )
            .actions(&[
                ME.casts(VAPORS),
                Resolve,
                ME.picks(Prop::Vanilla),
                stack(0),
                ME.life(22),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Card::Island, 2),
                ME.has(Zone::Library, Card::Swamp, 1),
            ]),
    ];
}
