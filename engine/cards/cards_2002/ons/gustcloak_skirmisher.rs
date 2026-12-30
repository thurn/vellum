// Generated from the card store by `just card header`: notes go below the end marker.
//! Gustcloak Skirmisher {3}{W}
//! Creature — Bird Soldier, 2/3
//!
//! Flying
//! Whenever this creature becomes blocked, you may untap it and remove it from combat.
// End of the generated card header.
// Provisional (unread 35b587e784fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = Printed::GustcloakSkirmisher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&may(
        you(),
        &sequence(&[
            Effect::Untap(this()),
            Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                this(),
            ))),
        ]),
    ))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
