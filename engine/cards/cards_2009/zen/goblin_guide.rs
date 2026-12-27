// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Guide {R}
//! Creature — Goblin Scout, 2/2
//!
//! Haste
//! Whenever this creature attacks, defending player reveals the top card of their library. If it's
//! a land card, that player puts it into their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinGuide
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        reveal(top_of_library(&Players::DefendingPlayer, 1)),
        if_then(
            Condition::Is(those(), Filter::Types(Types::LAND)),
            &return_to_hand(those()),
        ),
    ]))])
    .card();
