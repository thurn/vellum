// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Bomb {U}
//! Sorcery
//!
//! Each player may discard up to three cards. Mind Bomb deals damage to each player equal to 3
//! minus the number of cards they discarded this way.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindBomb
    .abilities(&[Ability::spell().effect(&sequence(&[
        discard_up_to(each_player(), 3),
        Effect::DealDamageSplit {
            from: this(),
            parts: &[(
                Recipients::Players(each_player()),
                Amount::Difference(
                    &Amount::Fixed(3),
                    &Amount::DiscardedThisWayBy(Players::ThatPlayer),
                ),
            )],
        },
    ]))])
    .card();
