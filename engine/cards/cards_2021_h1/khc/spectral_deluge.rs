// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Deluge {4}{U}{U}
//! Sorcery
//!
//! Return each creature your opponents control with toughness X or less to its owner's hand, where
//! X is the number of Islands you control.
//! Foretell {1}{U}{U} (During your turn, you may pay {2} and exile this card from your hand face
//! down. Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralDeluge
    .abilities(&[
        Ability::spell()
            .where_x()
            .effect(&return_to_hand(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::stat(
                    Stat::Toughness,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                    ])))),
                ),
            ])))),
        Ability::foretell(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Foretell(mana("{1}{U}{U}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
