// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Mine {2}
//! Artifact
//!
//! At the beginning of each player's draw step, if this artifact is untapped, that player draws an
//! additional card.
// End of the generated card header.
// Provisional (unread ab3590c38902, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlingMine
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer))
            .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))
            .effect(&draw(that_player(), 1)),
    ])
    .card();
