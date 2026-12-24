// Generated from the card store by `just card header`: notes go below the end marker.
//! Silent Sentinel {5}{W}{W}
//! Creature — Archon, 4/6
//!
//! Flying
//! Whenever this creature attacks, you may return target enchantment card from your graveyard to
//! the battlefield.
// End of the generated card header.
// Provisional (unread d0ab919d63bf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilentSentinel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&may(you(), &return_to_battlefield(target())))])
    .card();
