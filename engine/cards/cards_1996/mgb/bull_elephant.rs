// Generated from the card store by `just card header`: notes go below the end marker.
//! Bull Elephant {3}{G}
//! Creature — Elephant, 4/4
//!
//! When this creature enters, sacrifice it unless you return two Forests you control to their
//! owner's hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_FORESTS: CostPart = CostPart::return_n_to_hand(Filter::Subtype(Subtype::Forest), 2);

pub static CARD: CardDef = Printed::BullElephant
    .abilities(&[when_enters(&sequence(&[
        may_pay_cost(you(), Cost::part(&TWO_FORESTS)),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
