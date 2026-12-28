// Generated from the card store by `just card header`: notes go below the end marker.
//! Sungrass Egg {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Add {G}{W}. Draw a card. (Activate only as an instant.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Not a mana ability: drawing moves a card from the library (see CR 605.1a), so it uses the
// stack, and is activated only when its controller has priority.
pub static CARD: CardDef = Printed::SungrassEgg
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(1)),
                add_mana_of_kind(you(), ManaColor::White, Amount::Fixed(1)),
                draw(you(), 1),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
