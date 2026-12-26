// Generated from the card store by `just card header`: notes go below the end marker.
//! Bayou Groff {1}{G}
//! Creature — Plant Dog, 5/4
//!
//! As an additional cost to cast this spell, sacrifice a creature or pay {3}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BayouGroff
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::sacrifice(Filter::Types(Types::CREATURE))),
        Cost::mana(ManaCost::generic(3)),
    ])])
    .card();
