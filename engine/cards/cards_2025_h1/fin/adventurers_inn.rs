// Generated from the card store by `just card header`: notes go below the end marker.
//! Adventurer's Inn
//! Land — Town
//!
//! When this land enters, you gain 2 life.
//! {T}: Add {C}.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdventurersInn
    .abilities(&[
        when_enters(&gain_life(you(), 2)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Adventurer's Inn gains 2 life when it enters")
                .hand(P0, &[Card::AdventurersInn])
                .actions(&[ME.plays(Card::AdventurersInn), Resolve, ME.life(22)]),
        ];
}
