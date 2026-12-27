// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind's Dilation {5}{U}{U}
//! Enchantment
//!
//! Whenever an opponent casts their first spell each turn, that player exiles the top card of their
//! library. If it's a nonland card, you may cast it without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_PLAYER: Players = that_player();

pub static CARD: CardDef = Printed::MindsDilation
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::EachOpponent, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .effect(&sequence(&[
        exile(top_of_library(&THAT_PLAYER, 1)),
        if_then(
            Condition::Is(those(), nonland()),
            &may_cast_free(you(), those()),
        ),
    ]))])
    .card();
