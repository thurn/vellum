// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrogant Bloodlord {1}{B}{B}
//! Creature — Vampire Knight, 4/4
//!
//! Whenever this creature blocks or becomes blocked by a creature with power 1 or less, destroy
//! this creature at end of combat.
// End of the generated card header.
// Provisional (unread 289e93601a02, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::blocks_or_becomes_blocked_by(
    &const { Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(1)]) },
);

pub static CARD: CardDef = Printed::ArrogantBloodlord
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(this())),
    ])
    .card();
