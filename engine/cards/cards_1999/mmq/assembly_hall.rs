// Generated from the card store by `just card header`: notes go below the end marker.
//! Assembly Hall {5}
//! Artifact
//!
//! {4}, {T}: Reveal a creature card in your hand. Search your library for a card with the same name
//! as that card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssemblyHall
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose).most(1),
            ),
            reveal(those()),
            search(
                you(),
                Filter::SameNameAs(&Objects::Those),
                Found::RevealToHand,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
