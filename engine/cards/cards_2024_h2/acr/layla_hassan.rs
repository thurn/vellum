// Generated from the card store by `just card header`: notes go below the end marker.
//! Layla Hassan {3}{W}
//! Legendary Creature — Human Assassin, 3/4
//!
//! First strike
//! When Layla Hassan enters and whenever one or more Assassins you control deal combat damage to a
//! player, return target historic card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 6ef07ceaf114, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Subtype(Subtype::Assassin),
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);
const EVENT_TRIGGER_1: Trigger = Trigger::ENTERS.also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::LaylaHassan
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&EVENT_TRIGGER_1)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Whose(&Players::You), Filter::Historic]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
