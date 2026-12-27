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

pub static CARD: CardDef = Printed::ExplosiveRevelation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            reveal_until_then(
                you(),
                nonland(),
                &Revealed {
                    found: PutTo::Hand { reveal: false },
                    rest: LibraryRest::Bottom(LibraryOrder::Any),
                    matches: 1,
                },
            ),
            Effect::DealDamage {
                to: Recipients::target(vellum_card::SpecIx::new(0)),
                // With no nonland card the last one revealed is a land, whose mana value is 0.
                amount: Amount::ManaValue(Objects::LastOfThose),
            },
        ]))])
    .card();
