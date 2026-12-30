// Generated from the card store by `just card header`: notes go below the end marker.
//! Credit Voucher {2}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Shuffle any number of cards from your hand into your library,
//! then draw that many cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreditVoucher
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                choose_any_number(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Any),
                    Prompt::new(Purpose::Choose),
                ),
                shuffle_into(you(), those()),
                Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
