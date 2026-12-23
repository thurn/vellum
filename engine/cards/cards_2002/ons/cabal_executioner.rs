// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Executioner {2}{B}{B}
//! Creature — Human Cleric, 2/2
//!
//! Whenever this creature deals combat damage to a player, that player sacrifices a creature of
//! their choice.
//! Morph {3}{B}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft 16c6232cc7ed: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::CabalExecutioner
        .abilities(&[
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
                &sacrifice_chosen(that_player(), Filter::Types(Types::CREATURE), 1),
            ),
        ])
        .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{B}{B}")))])
        .card();
