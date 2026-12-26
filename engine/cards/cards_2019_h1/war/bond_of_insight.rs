// Generated from the card store by `just card header`: notes go below the end marker.
//! Bond of Insight {3}{U}
//! Sorcery
//!
//! Each player mills four cards. Return up to two instant and/or sorcery cards from your graveyard
//! to your hand. Exile Bond of Insight.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::BondOfInsight
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(each_player(), 4),
        sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: cards_in(
                    Zone::Graveyard,
                    &you(),
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                ),
                count: Amount::Fixed(2),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
            },
            return_to_hand(those()),
        ]),
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
