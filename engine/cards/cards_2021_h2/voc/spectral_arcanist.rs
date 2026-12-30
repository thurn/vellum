// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Arcanist {3}{U}
//! Creature — Spirit Wizard, 3/2
//!
//! Flying
//! When this creature enters, you may cast an instant or sorcery spell with mana value less than or
//! equal to the number of Spirits you control from a graveyard without paying its mana cost. If
//! that spell would be put into a graveyard, exile it instead.
// End of the generated card header.

use crate::prelude::*;

const SPIRITS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Spirit),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::SpectralArcanist
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&may_cast_on(
        you(),
        cards_in(
            Zone::Graveyard,
            &Players::EachPlayer,
            Filter::All(&[instant_or_sorcery(), mana_value_at_most_amount(&SPIRITS)]),
        ),
        &const { CastTerms::FREE.exiled_instead() },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
