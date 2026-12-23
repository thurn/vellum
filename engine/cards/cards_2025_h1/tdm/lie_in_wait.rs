// Generated from the card store by `just card header`: notes go below the end marker.
//! Lie in Wait {B}{G}{U}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand. Lie in Wait deals damage equal to
//! that card's power to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LieInWait
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(Filter::All(&[creature(), yours()])),
            TargetSpec::creature(),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            },
        ]))])
    .card();
