// Generated from the card store by `just card header`: notes go below the end marker.
//! Recall {X}{X}{U}
//! Sorcery
//!
//! Discard X cards, then return a card from your graveyard to your hand for each card discarded
//! this way. Exile Recall.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Recall
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::X,
        },
        Effect::ChooseCards {
            player: you(),
            among: cards_in(Zone::Graveyard, &Players::You, Filter::Any),
            count: Amount::ThatMany,
            limit: PickLimit::Exactly,
            prompt: Prompt::new(Purpose::Choose),
        },
        return_to_hand(those()),
        exile(this()),
    ]))])
    .card();
