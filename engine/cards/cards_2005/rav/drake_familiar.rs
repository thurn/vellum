// Generated from the card store by `just card header`: notes go below the end marker.
//! Drake Familiar {1}{U}
//! Creature — Drake, 2/1
//!
//! Flying
//! When this creature enters, sacrifice it unless you return an enchantment to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrakeFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            permanents(Filter::Types(Types::ENCHANTMENT)),
            Prompt::new(Purpose::ReturnToHandCost)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
