// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Ripley Vance {2}{R}
//! Legendary Creature — Human Pirate, 3/2
//!
//! Whenever you cast your third spell each turn, put a +1/+1 counter on Captain Ripley Vance, then
//! it deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread 3a4b351d9e10, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CaptainRipleyVance
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(3)),
    )
    .target(&TargetSpec::any_target())
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Power(Objects::This),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
