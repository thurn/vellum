// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of the Bloody Tome {2}{U}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, that player mills two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfTheBloodyTome
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted))
            .effect(&mill(that_player(), 2)),
    ])
    .card();
