// Generated from the card store by `just card header`: notes go below the end marker.
//! Wrathful Red Dragon {3}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! Whenever a Dragon you control is dealt damage, it deals that much damage to any target that
//! isn't a Dragon.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, Subject, TargetKind};

const DRAGON: Filter = Filter::Subtype(Subtype::Dragon);

/// Any target that isn't a Dragon. The filter is read for permanents, so a player is one too.
static NOT_A_DRAGON: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::All(&[
        Filter::Types(
            Types::CREATURE
                .union(Types::PLANESWALKER)
                .union(Types::BATTLE),
        ),
        Filter::Not(&DRAGON),
    ]),
);

pub static CARD: CardDef = Printed::WrathfulRedDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::is_dealt_damage(
        Subject::A(Filter::All(&[DRAGON, yours()])),
        false,
    ))
    .target(&NOT_A_DRAGON)
    .effect(&damage_from(
        Objects::TriggeredOn,
        &Recipients::target(SpecIx::new(0)),
        Amount::Carried,
    ))])
    .card();
