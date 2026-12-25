// Generated from the card store by `just card header`: notes go below the end marker.
//! Torch the Witness {X}{R}
//! Sorcery
//!
//! Torch the Witness deals twice X damage to target creature. If excess damage was dealt to that
//! creature this way, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this
//! token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

pub static CARD: CardDef = Printed::TorchTheWitness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Times(2, &Amount::X),
            },
            if_then(
                Condition::Compare(
                    Amount::ExcessDamage(target()),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &investigate(),
            ),
        ]))])
    .card()
    .creating(&[&CLUE]);
