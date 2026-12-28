// Generated from the card store by `just card header`: notes go below the end marker.
//! Jessica Jones, Private Eye {2}{R}
//! Legendary Creature — Human Detective Hero, 2/3
//!
//! {T}, Put a stun counter on Jessica Jones: Exile the top X cards of your library, where X is
//! Jessica Jones's power. You may play those cards this turn. (If a permanent with a stun counter
//! would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JessicaJonesPrivateEye
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::put_on_this(CounterKind::Stun, 1),
    ]))
    .effect(&sequence(&[
        exile(top_of_library_amount(&you(), &Amount::Power(Objects::This))),
        permit_cast(
            you(),
            those(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))
    .where_x()])
    .card();
