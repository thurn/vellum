// Generated from the card store by `just card header`: notes go below the end marker.
//! Revive the Fallen {1}{B}
//! Sorcery
//!
//! Return target creature card from a graveyard to its owner's hand. Clash with an opponent. If you
//! win, return Revive the Fallen to its owner's hand. (Each clashing player reveals the top card of
//! their library, then puts that card on their choice of the top or bottom. A player wins if their
//! card had a greater mana value.)
// End of the generated card header.
// Provisional (unread de3a66b1f3a5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReviveTheFallen
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            clash_with_an_opponent(),
            if_then(if_you_win_the_clash(), &return_to_hand(this())),
        ]))])
    .card();
