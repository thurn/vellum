// Generated from the card store by `just card header`: notes go below the end marker.
//! Walk with the Ancestors {4}{G}
//! Sorcery
//!
//! Return up to one target permanent card from your graveyard to your hand. Discover 4. (Exile
//! cards from the top of your library until you exile a nonland card with mana value 4 or less.
//! Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a
//! random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(4));

pub static CARD: CardDef = Printed::WalkWithTheAncestors
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]))
            .optional(),
        )
        .effect(&sequence(&[return_to_hand(target()), DISCOVER]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
