// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomskar Oracle {2}{W}
//! Creature — Human Cleric, 3/2
//!
//! Whenever you cast your second spell each turn, you gain 2 life.
//! Foretell {W} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread e934e90f6f3d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomskarOracle
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&gain_life(you(), 2)),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{W}"))])
    .card();
