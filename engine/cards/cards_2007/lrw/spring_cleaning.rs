// Generated from the card store by `just card header`: notes go below the end marker.
//! Spring Cleaning {1}{G}
//! Instant
//!
//! Destroy target enchantment. Clash with an opponent. If you win, destroy all enchantments your
//! opponents control. (Each clashing player reveals the top card of their library, then puts that
//! card on their choice of the top or bottom. A player wins if their card had a greater mana
//! value.)
// End of the generated card header.
// Provisional (unread 8979dc874efc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpringCleaning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            clash_with_an_opponent(),
            if_then(
                if_you_win_the_clash(),
                &destroy(permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
            ),
        ]))])
    .card();
