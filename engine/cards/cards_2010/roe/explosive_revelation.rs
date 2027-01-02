// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Revelation {3}{R}{R}
//! Sorcery
//!
//! Choose any target. Reveal cards from the top of your library until you reveal a nonland card.
//! Explosive Revelation deals damage equal to that card's mana value to that permanent or player.
//! Put the nonland card into your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::ExplosiveRevelation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            reveal_until(you(), nonland()),
            Effect::DealDamage {
                to: Recipients::target(vellum_card::SpecIx::new(0)),
                // With no nonland card the last one revealed is empty, whose mana value is 0.
                amount: Amount::ManaValue(Objects::LastOfThose),
            },
            return_to_hand(matching(&REVEALED, nonland())),
            put_into_library(REVEALED, LibraryPosition::BottomAnyOrder),
        ]))])
    .card();
