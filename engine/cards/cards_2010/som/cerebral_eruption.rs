// Generated from the card store by `just card header`: notes go below the end marker.
//! Cerebral Eruption {2}{R}{R}
//! Sorcery
//!
//! Target opponent reveals the top card of their library. Cerebral Eruption deals damage equal to
//! the revealed card's mana value to that player and each creature that player controls. If a land
//! card is revealed this way, return Cerebral Eruption to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REVEALED: Amount = Amount::ManaValue(top_of_library(&target_player(), 1));
pub static CARD: CardDef = Printed::CerebralEruption
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(top_of_library(&target_player(), 1)),
            Effect::DealDamage {
                to: Recipients::Both(
                    target_player(),
                    permanents_controlled_by(&target_player(), creature()),
                ),
                amount: REVEALED,
            },
            if_then(
                Condition::Is(top_of_library(&target_player(), 1), land()),
                &return_to_hand(this()),
            ),
        ]))])
    .card();
