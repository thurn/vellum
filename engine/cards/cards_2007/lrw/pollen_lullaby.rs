// Generated from the card store by `just card header`: notes go below the end marker.
//! Pollen Lullaby {1}{W}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn. Clash with an opponent. If you win,
//! creatures that player controls don't untap during the player's next untap step. (Each clashing
//! player reveals the top card of their library, then puts that card on their choice of the top or
//! bottom. A player wins if their card had a greater mana value.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PollenLullaby
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_damage(
            Recipients::Both(Players::EachPlayer, permanents(Filter::Any)),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
        clash_with_an_opponent(),
        if_then(
            if_you_win_the_clash(),
            &Effect::Keyword(&KeywordEffect::NextTime(NextTime::KeepTapped(
                Players::ClashOpponent,
                Types::CREATURE,
            ))),
        ),
    ]))])
    .card();
