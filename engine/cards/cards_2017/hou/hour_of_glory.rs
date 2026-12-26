// Generated from the card store by `just card header`: notes go below the end marker.
//! Hour of Glory {3}{B}
//! Instant
//!
//! Exile target creature. If that creature was a God, its controller reveals their hand and exiles
//! all cards from it with the same name as that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HourOfGlory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::Subtype(Subtype::God)),
            &sequence(&[
                exile(target()),
                reveal(hand_of(&Players::ControllerOf(target()))),
                exile(cards_in(
                    Zone::Hand,
                    &Players::ControllerOf(target()),
                    Filter::SameNameAs(&target()),
                )),
            ]),
            &exile(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Hour of Glory on a God also exiles the card of that name in its controller's hand",
    )
    .interaction(&[Card::HazoretTheFervent])
    .battlefield(P0, &[Card::Swamp; 4])
    .battlefield(P1, &[Card::HazoretTheFervent])
    .hand(P0, &[Card::HourOfGlory])
    .hand(P1, &[Card::HazoretTheFervent, Card::Island])
    .actions(&[
        ME.casts(Card::HourOfGlory),
        Resolve,
        THEM.has(Zone::Exile, Card::HazoretTheFervent, 2),
        THEM.has(Zone::Hand, Card::Island, 1),
    ])];
}
