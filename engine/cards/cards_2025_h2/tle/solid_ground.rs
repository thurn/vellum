// Generated from the card store by `just card header`: notes go below the end marker.
//! Solid Ground {3}{G}
//! Enchantment
//!
//! When this enchantment enters, earthbend 3. (Target land you control becomes a 0/0 creature with
//! haste that's still a land. Put three +1/+1 counters on it. When it dies or is exiled, return it
//! to the battlefield tapped.)
//! If one or more +1/+1 counters would be put on a permanent you control, that many plus one +1/+1
//! counters are put on it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolidGround
    .abilities(&[
        when_enters(&earthbend(target(), Amount::Fixed(3))).target(&earthbend_target()),
        Ability::replacing(&Replacement::counters_put(
            &Filter::Whose(&Players::You),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
