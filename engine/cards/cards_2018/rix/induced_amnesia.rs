// Generated from the card store by `just card header`: notes go below the end marker.
//! Induced Amnesia {2}{U}
//! Enchantment
//!
//! When this enchantment enters, target player exiles all cards from their hand face down, then
//! draws that many cards.
//! When this enchantment is put into a graveyard from the battlefield, return the exiled cards to
//! their owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InducedAmnesia
    .abilities(&[
        when_enters(&sequence(&[
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinked(hand_of(&target_player())),
            )),
            Effect::Draw {
                player: target_player(),
                count: Amount::ThatMany,
            },
        ]))
        .target(&TargetSpec::player()),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(exiled_with_this())),
    ])
    .card();
