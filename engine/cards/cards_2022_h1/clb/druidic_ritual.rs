// Generated from the card store by `just card header`: notes go below the end marker.
//! Druidic Ritual {2}{G}
//! Sorcery
//!
//! You may mill three cards. Then return up to one creature card and up to one land card from your
//! graveyard to your hand. (To mill a card, put the top card of your library into your graveyard.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DruidicRitual
    .abilities(&[Ability::spell().effect(&sequence(&[
        may(you(), &mill(you(), 3)),
        sequence(&[
            choose_one_of_each(
                you(),
                Objects::Matching(
                    &cards_in(Zone::Graveyard, &you(), Filter::Any),
                    Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
                ),
                Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
