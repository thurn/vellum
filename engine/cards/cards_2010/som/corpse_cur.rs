// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Cur {4}
//! Artifact Creature — Phyrexian Dog, 2/2
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! When this creature enters, you may return target creature card with infect from your graveyard
//! to your hand.
// End of the generated card header.
// Provisional (unread 505691a7678b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorpseCur
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::INFECT),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();
