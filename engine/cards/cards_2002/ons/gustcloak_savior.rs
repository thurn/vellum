// Generated from the card store by `just card header`: notes go below the end marker.
//! Gustcloak Savior {4}{W}
//! Creature — Bird Soldier, 3/4
//!
//! Flying
//! Whenever a creature you control becomes blocked, you may untap that creature and remove it from
//! combat.
// End of the generated card header.
// Provisional (unread c8953160acfc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GustcloakSavior
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &sequence(&[
            Effect::Untap(that_card()),
            Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                that_card(),
            ))),
        ]),
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::And]).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
