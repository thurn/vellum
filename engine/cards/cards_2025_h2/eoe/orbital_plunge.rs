// Generated from the card store by `just card header`: notes go below the end marker.
//! Orbital Plunge {3}{R}
//! Sorcery
//!
//! Orbital Plunge deals 6 damage to target creature. If excess damage was dealt this way, create a
//! Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token: Search your library for a
//! basic land card, put it onto the battlefield tapped, then shuffle.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::OrbitalPlunge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            if_then(
                Condition::Compare(
                    Amount::ExcessDamage(target()),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &create_tokens(you(), &LANDER, 1),
            ),
        ]))])
    .card()
    .creating(&[&LANDER]);
