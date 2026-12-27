// Generated from the card store by `just card header`: notes go below the end marker.
//! Riddle of Lightning {3}{R}{R}
//! Instant
//!
//! Choose any target. Scry 3, then reveal the top card of your library. Riddle of Lightning deals
//! damage equal to that card's mana value to that permanent or player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RiddleOfLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            scry(you(), 3),
            reveal(top_of_library(&Players::You, 1)),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaValue(top_of_library(&Players::You, 1)),
            },
        ]))])
    .card();
