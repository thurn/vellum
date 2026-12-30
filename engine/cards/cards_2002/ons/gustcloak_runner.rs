// Generated from the card store by `just card header`: notes go below the end marker.
//! Gustcloak Runner {W}
//! Creature — Human Soldier, 1/1
//!
//! Whenever this creature becomes blocked, you may untap it and remove it from combat.
// End of the generated card header.
// Provisional (unread 75f68867aa09, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = Printed::GustcloakRunner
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
