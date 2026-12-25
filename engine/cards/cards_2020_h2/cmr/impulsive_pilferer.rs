// Generated from the card store by `just card header`: notes go below the end marker.
//! Impulsive Pilferer {R}
//! Creature — Goblin Pirate, 1/1
//!
//! When this creature dies, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Encore {3}{R} ({3}{R}, Exile this card from your graveyard: For each opponent, create a token
//! copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (unread 30dc97007372, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ImpulsivePilferer
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::encore(
            mana("{3}{R}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card()
    .creating(&[&TREASURE]);
