// Generated from the card store by `just card header`: notes go below the end marker.
//! Krark-Clan Engineers {3}{R}
//! Creature — Goblin Artificer, 2/2
//!
//! {R}, Sacrifice two artifacts: Destroy target artifact.
// End of the generated card header.
// Provisional (unread fb1151dd66f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrarkClanEngineers
    .abilities(&[Ability::activated(Cost::of(
        mana("{R}"),
        &[CostPart::sacrifice_n(Filter::Types(Types::ARTIFACT), 2)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&destroy(target()))])
    .card();
