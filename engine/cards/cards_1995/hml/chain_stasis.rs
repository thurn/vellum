// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain Stasis {U}
//! Instant
//!
//! You may tap or untap target creature. Then that creature's controller may pay {2}{U}. If the
//! player does, they may copy this spell and may choose a new target for that copy.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainStasis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            ),
            may_pay_cost(its_controller(), Cost::of(mana("{2}{U}"), &[])),
            if_then(
                Condition::Did,
                &may(
                    its_controller(),
                    &copy_spell_for(its_controller(), Objects::This),
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Chain Stasis taps a creature whose controller declines to pay for a copy",
    )
    .hand(P0, &[Card::ChainStasis, Card::Island])
    .battlefield(P0, &[Card::Island])
    .battlefield(
        P1,
        &[Card::Island, Card::Island, Card::Island, Card::GrizzlyBears],
    )
    .library(P0, &[Card::Island, Card::Island])
    .library(P1, &[Card::Island, Card::Island])
    .actions(&[
        ME.casts(Card::ChainStasis),
        Resolve,
        ME.yes(),
        THEM.no(),
        THEM.tapped(Card::GrizzlyBears, 1),
        THEM.tapped(Card::Island, 0),
        ME.has(Zone::Graveyard, Card::ChainStasis, 1),
    ])];
}
