// Generated from the card store by `just card header`: notes go below the end marker.
//! Redeem the Lost {1}{W}
//! Instant
//!
//! Target creature you control gains protection from the color of your choice until end of turn.
//! Clash with an opponent. If you win, return Redeem the Lost to its owner's hand. (Each clashing
//! player reveals the top card of their library, then puts that card on their choice of the top or
//! bottom. A player wins if their card had a greater mana value.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedeemTheLost
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
            clash_with_an_opponent(),
            if_then(if_you_win_the_clash(), &return_to_hand(this())),
        ]))])
    .card();
