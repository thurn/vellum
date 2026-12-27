// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghoulraiser {1}{B}{B}
//! Creature — Zombie, 2/2
//!
//! When this creature enters, return a Zombie card at random from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ghoulraiser
    .abilities(&[when_enters(&sequence(&[
        choose_at_random(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Subtype(Subtype::Zombie),
        )),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Ghoulraiser returns a Zombie card from your graveyard and leaves non-Zombies",
    )
    .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
    .hand(P0, &[Card::Ghoulraiser])
    .graveyard(P0, &[Card::Ghoulraiser, Card::HillGiant])
    .actions(&[
        ME.casts(Card::Ghoulraiser),
        Resolve,
        Resolve,
        ME.has(Zone::Hand, Card::Ghoulraiser, 1),
        ME.has(Zone::Graveyard, Card::HillGiant, 1),
    ])];
}
