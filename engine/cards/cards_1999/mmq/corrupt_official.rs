// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupt Official {4}{B}
//! Creature — Human Minion, 3/1
//!
//! {2}{B}: Regenerate this creature.
//! Whenever this creature becomes blocked, defending player discards a card at random.
// End of the generated card header.
// Provisional (unread 751e95967ab3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptOfficial
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{B}"))).effect(&regenerate(this())),
        Ability::triggered(&Trigger::BECOMES_BLOCKED)
            .effect(&discard_at_random(defending_player(), Amount::Fixed(1))),
    ])
    .card();
