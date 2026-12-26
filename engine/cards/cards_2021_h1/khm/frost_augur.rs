// Generated from the card store by `just card header`: notes go below the end marker.
//! Frost Augur {U}
//! Snow Creature — Human Wizard, 1/2
//!
//! {S}, {T}: Look at the top card of your library. If it's a snow card, you may reveal it and put
//! it into your hand. ({S} can be paid with one mana from a snow source.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostAugur
    .abilities(&[
        Ability::activated(Cost::of(mana("{S}"), &[CostPart::TAP])).effect(&sequence(&[
            look_at(you(), top_of_library(&Players::You, 1)),
            may_choose(
                you(),
                Objects::Matching(&those(), Filter::Supertypes(Supertypes::SNOW)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            reveal(those()),
            return_to_hand(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
