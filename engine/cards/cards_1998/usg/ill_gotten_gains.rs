// Generated from the card store by `just card header`: notes go below the end marker.
//! Ill-Gotten Gains {2}{B}{B}
//! Sorcery
//!
//! Exile Ill-Gotten Gains. Each player discards their hand, then returns up to three cards from
//! their graveyard to their hand.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllGottenGains
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(this()),
        discard_cards(hand_of(&each_player())),
        for_each_player(
            each_player(),
            &Effect::ChooseCards {
                player: that_player(),
                among: cards_in(Zone::Graveyard, &that_player(), Filter::Any),
                count: Amount::Fixed(3),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
        ),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
