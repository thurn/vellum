// Generated from the card store by `just card header`: notes go below the end marker.
//! Hell to Pay {X}{R}
//! Sorcery
//!
//! Hell to Pay deals X damage to target creature. Create a number of tapped Treasure tokens equal
//! to the amount of excess damage dealt to that creature this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::HellToPay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            },
            create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::ExcessDamage(target()),
                Arrival::TAPPED,
            ),
        ]))])
    .card()
    .creating(&[&TREASURE]);
