// Generated from the card store by `just card header`: notes go below the end marker.
//! Flux {2}{U}
//! Sorcery
//!
//! Each player discards any number of cards, then draws that many cards.
//! Draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flux
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_up_to(each_player(), u8::MAX),
        for_each_player(
            each_player(),
            &Effect::Draw {
                player: Players::ThatPlayer,
                count: Amount::DiscardedThisWayBy(Players::ThatPlayer),
            },
        ),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
