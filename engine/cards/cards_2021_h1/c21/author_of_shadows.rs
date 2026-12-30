// Generated from the card store by `just card header`: notes go below the end marker.
//! Author of Shadows {4}{B}
//! Creature — Shade Warlock, 3/3
//!
//! When this creature enters, exile all opponents' graveyards. Choose a nonland card exiled this
//! way. You may cast that card for as long as it remains exiled, and you may spend mana as though
//! it were mana of any color to cast that spell.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuthorOfShadows
    .abilities(&[when_enters(&sequence(&[
        exile(cards_in(Zone::Graveyard, &each_opponent(), Filter::Any)),
        choose(
            you(),
            matching(&Objects::ExiledThisWay, nonland()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.any_color(),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
