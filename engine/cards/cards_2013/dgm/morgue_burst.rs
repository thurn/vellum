// Generated from the card store by `just card header`: notes go below the end marker.
//! Morgue Burst {4}{B}{R}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand. Morgue Burst deals damage to any
//! target equal to the power of the card returned this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MorgueBurst
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(Filter::All(&[creature(), yours()])),
            TargetSpec::any_target(),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Power(target()),
            },
        ]))])
    .card();
