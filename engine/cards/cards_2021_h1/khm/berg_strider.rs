// Generated from the card store by `just card header`: notes go below the end marker.
//! Berg Strider {4}{U}
//! Snow Creature — Giant Wizard, 4/4
//!
//! When this creature enters, tap target artifact or creature an opponent controls. If {S} was
//! spent to cast this spell, that permanent doesn't untap during its controller's next untap step.
//! ({S} is mana from a snow source.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BergStrider
    .abilities(&[when_enters(&sequence(&[
        Effect::Tap(target()),
        Effect::If {
            condition: Condition::SpentSnowMana,
            then: &skip_next_untap(target()),
            otherwise: None,
        },
    ]))
    .target(&TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
        Filter::Whose(&Players::EachOpponent),
    ])))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
