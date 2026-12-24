// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Frost {1}{U}{U}
//! Creature — Wall, 0/7
//!
//! Defender
//! Whenever this creature blocks a creature, that creature doesn't untap during its controller's
//! next untap step.
// End of the generated card header.
// Provisional (unread c28619fd4672, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfFrost
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .effect(&skip_next_untap(Objects::TriggeredOn)),
    ])
    .card();
