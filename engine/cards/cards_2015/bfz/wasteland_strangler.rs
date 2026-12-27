// Generated from the card store by `just card header`: notes go below the end marker.
//! Wasteland Strangler {2}{B}
//! Creature — Eldrazi Processor, 3/2
//!
//! Devoid (This card has no color.)
//! When this creature enters, you may put a card an opponent owns from exile into that player's
//! graveyard. If you do, target creature gets -3/-3 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WastelandStrangler
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of_parts(&[CostPart::process(1)])),
            if_then(
                if_you_do(),
                &modify(
                    target(),
                    &[Modification::ModifyPt(-3, -3)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
