// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackdown Construct {4}
//! Artifact Creature — Construct, 2/2
//!
//! Whenever you activate an ability of an artifact or creature that isn't a mana ability, this
//! creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrackdownConstruct
    .abilities(&[Ability::triggered(&Trigger::activates_ability_of(
        Players::You,
        Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
