// Generated from the card store by `just card header`: notes go below the end marker.
//! Geothermal Kami {3}{G}
//! Creature — Spirit, 4/3
//!
//! When this creature enters, you may return an enchantment you control to its owner's hand. If you
//! do, you gain 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeothermalKami
    .abilities(&[when_enters(&sequence(&[
        sequence(&[
            may_choose(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::ENCHANTMENT)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        if_then(Condition::Did, &gain_life(you(), 3)),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
