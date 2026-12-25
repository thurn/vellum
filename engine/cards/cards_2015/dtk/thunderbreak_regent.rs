// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderbreak Regent {2}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Whenever a Dragon you control becomes the target of a spell or ability an opponent controls,
//! this creature deals 3 damage to that player.
// End of the generated card header.
// Provisional (unread 1a649b569cdb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Dragon),
        Filter::Whose(&Players::You),
    ])),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::ThunderbreakRegent
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&deal_damage_to(that_player(), 3))])
    .card();
