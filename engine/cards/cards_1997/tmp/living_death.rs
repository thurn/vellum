// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Death {3}{B}{B}
//! Sorcery
//!
//! Each player exiles all creature cards from their graveyard, then sacrifices all creatures they
//! control, then puts all cards they exiled this way onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingDeath
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(cards_in(Zone::Graveyard, &each_player(), creature())),
        sacrifice(permanents(creature())),
        // Each exiled card came from its owner's graveyard, so returning under owner's control
        // puts each player's exiled cards onto the battlefield under their control.
        return_to_battlefield(Objects::ExiledThisWay),
    ]))])
    .card();
