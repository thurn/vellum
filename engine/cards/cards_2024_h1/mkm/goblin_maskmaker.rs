// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Maskmaker {R}
//! Creature — Goblin Citizen, 1/2
//!
//! Whenever this creature attacks, face-down spells you cast this turn cost {1} less to cast.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinMaskmaker
    .abilities(&[whenever_attacks(&change_rule(
        &RuleChange::spell_costs(Players::You, Filter::FaceDown, SpellCost::Less(1)),
        Duration::EndOfTurn,
    ))])
    .card();
