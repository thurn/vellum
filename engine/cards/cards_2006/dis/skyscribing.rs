// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyscribing {X}{U}{U}
//! Sorcery
//!
//! Each player draws X cards.
//! Forecast — {2}{U}, Reveal this card from your hand: Each player draws a card. (Activate only
//! during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skyscribing
    .abilities(&[
        Ability::spell().effect(&Effect::Draw {
            player: each_player(),
            count: Amount::X,
        }),
        Ability::activated(Cost::of(
            mana("{2}{U}"),
            &[CostPart::This(CostAction::Reveal)],
        ))
        .in_hand()
        .once_each_turn()
        .during_your_upkeep()
        .effect(&draw(each_player(), 1)),
    ])
    .card();
