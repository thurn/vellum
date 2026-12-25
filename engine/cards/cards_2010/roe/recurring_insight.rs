// Generated from the card store by `just card header`: notes go below the end marker.
//! Recurring Insight {4}{U}{U}
//! Sorcery
//!
//! Draw cards equal to the number of cards in target opponent's hand.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread ccfa175d7894, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecurringInsight
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Count(&hand_of(&target_player())),
            }),
        Ability::rebound(),
    ])
    .card();
