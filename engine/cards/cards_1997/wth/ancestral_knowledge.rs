// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Knowledge {1}{U}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When this enchantment enters, look at the top ten cards of your library, then exile any number
//! of them and put the rest back on top of your library in any order.
//! When this enchantment leaves the battlefield, shuffle your library.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralKnowledge
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(10),
            take: Taken::Choose(&Choose {
                filter: Filter::Any,
                count: u8::MAX,
                up_to: true,
                to: PutTo::Exile,
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Top,
        }),
        when_leaves(&shuffle(Players::You)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
