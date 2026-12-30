// Generated from the card store by `just card header`: notes go below the end marker.
//! Mask of the Schemer {2}{U}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals combat damage to a player, it connives X, where X is the amount
//! of damage it dealt to that player. (Draw X cards, then discard X cards. Put a +1/+1 counter on
//! that creature for each nonland card discarded this way.)
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, KeywordEffect, Subject};

static CONNIVE_DAMAGE: KeywordEffect = KeywordEffect::Connive {
    objects: Objects::TriggeredOn,
    count: Amount::Carried,
};

pub static CARD: CardDef = Printed::MaskOfTheSchemer
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&Effect::Keyword(&CONNIVE_DAMAGE)),
        Ability::equip(mana("{2}")),
    ])
    .card();
