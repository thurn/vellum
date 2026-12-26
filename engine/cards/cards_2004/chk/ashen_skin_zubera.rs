// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashen-Skin Zubera {1}{B}
//! Creature — Zubera Spirit, 1/2
//!
//! When this creature dies, target opponent discards a card for each Zubera that died this turn.
// End of the generated card header.
// Provisional (unread 4a8396868de2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshenSkinZubera
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::opponent())
        .effect(&Effect::Discard {
            player: target_player(),
            count: Amount::Tally(
                Players::EachPlayer,
                Tally::ZoneMoves(ZoneMoves::died(&Filter::Subtype(Subtype::Zubera))),
                Span::ThisTurn,
            ),
        })])
    .card();
