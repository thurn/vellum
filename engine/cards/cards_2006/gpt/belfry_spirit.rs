// Generated from the card store by `just card header`: notes go below the end marker.
//! Belfry Spirit {3}{W}{W}
//! Creature — Spirit, 1/1
//!
//! Flying
//! Haunt (When this creature dies, exile it haunting target creature.)
//! When this creature enters or the creature it haunts dies, create two 1/1 black Bat creature
//! tokens with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Belfry Spirit
static BAT: CardDef = Token::BatToken.keywords(Keywords::FLYING).card();

static ENTERS_OR_HAUNTED_DIES: Trigger = Trigger::ENTERS.also(&Trigger::HAUNTED_CREATURE_DIES);

pub static CARD: CardDef = Printed::BelfrySpirit
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::haunt(),
        Ability::triggered(&ENTERS_OR_HAUNTED_DIES)
            .in_zones(ZoneSet::BATTLEFIELD.union(ZoneSet::EXILE))
            .effect(&create_tokens(you(), &BAT, 2)),
    ])
    .card()
    .creating(&[&BAT]);
