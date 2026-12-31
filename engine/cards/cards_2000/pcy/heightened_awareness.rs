// Generated from the card store by `just card header`: notes go below the end marker.
//! Heightened Awareness {3}{U}{U}
//! Enchantment
//!
//! As this enchantment enters, discard your hand.
//! At the beginning of your draw step, draw an additional card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeightenedAwareness
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::Also)).effect(&Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        }),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You)).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AWARENESS: &str = Card::HeightenedAwareness;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("your hand is discarded as it enters, before anyone can respond")
                .battlefield(P0, &[Card::Island; 5])
                .hand(P0, &[AWARENESS, Prop::Instant, Prop::Vanilla])
                .actions(&[
                    ME.casts(AWARENESS),
                    Resolve,
                    ME.controls(AWARENESS, 1),
                    ME.has(Zone::Graveyard, Prop::Instant, 1),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.has(Zone::Hand, Prop::Instant, 0),
                ]),
        ];
}
