// Generated from the card store by `just card header`: notes go below the end marker.
//! Blast of Genius {4}{U}{R}
//! Sorcery
//!
//! Choose any target. Draw three cards, then discard a card. Blast of Genius deals damage equal to
//! the discarded card's mana value to that permanent or player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BlastOfGenius
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            draw(you(), 3),
            discard(you(), 1),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaValue(those()),
            },
        ]))])
    .card();
