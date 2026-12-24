// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunted Cadaver {3}{B}
//! Creature — Zombie, 2/2
//!
//! Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, that
//! player discards three cards.
//! Morph {1}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread 49718c65749b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HauntedCadaver
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &discard(that_player(), 3)),
        ])),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{B}")))])
    .card();
