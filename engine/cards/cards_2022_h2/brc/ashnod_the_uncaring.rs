// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashnod the Uncaring {2}{U}{B}{R}
//! Legendary Creature — Human Artificer, 1/4
//!
//! Deathtouch
//! Whenever you activate an ability of an artifact or creature that isn't a mana ability, if one or
//! more permanents were sacrificed to activate it, you may copy that ability. You may choose new
//! targets for the copy. (Sacrificing an artifact for mana to activate an ability doesn't count.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An ability of an artifact or creature that isn't a mana ability", its cost paid by a sacrifice.
const PAID_BY_SACRIFICE: Trigger = Trigger::activates_by_sacrifice(
    Players::You,
    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::AshnodTheUncaring
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&PAID_BY_SACRIFICE)
        .effect(&may(you(), &copy_spell(Objects::TriggeredOn)))])
    .card();
