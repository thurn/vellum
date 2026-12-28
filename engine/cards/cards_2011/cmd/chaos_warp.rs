// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Warp {2}{R}
//! Instant
//!
//! The owner of target permanent shuffles it into their library, then reveals the top card of their
//! library. If it's a permanent card, they put it onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OWNER: Players = owner_of(target());

pub static CARD: CardDef = Printed::ChaosWarp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&sequence(&[
            shuffle_into(owner_of(target()), target()),
            reveal(top_of_library(&OWNER, 1)),
            if_then(
                Condition::Is(those(), Filter::Types(Types::PERMANENT)),
                &put_onto_battlefield(&onto_battlefield_under(those(), owner_of(target()))),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WARP: &str = Card::ChaosWarp;

    // The library holds only lands, so whichever card the shuffle leaves on top is a permanent.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Chaos Warp's target's owner puts the permanent card they reveal onto the battlefield",
    )
    .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
    .battlefield(P1, &[Card::Island])
    .hand(P0, &[WARP])
    .actions(&[
        ME.casts(WARP),
        ME.targets(Card::Island),
        Resolve,
        THEM.has(Zone::Battlefield, Card::Island, 1),
        THEM.has(Zone::Library, Card::Island, 1),
    ])];
}
