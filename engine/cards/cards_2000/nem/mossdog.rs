// Generated from the card store by `just card header`: notes go below the end marker.
//! Mossdog {G}
//! Creature — Plant Dog, 1/1
//!
//! Whenever this creature becomes the target of a spell or ability an opponent controls, put a
//! +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 2637e3a3590a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mossdog
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                vellum_card::Subject::This,
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
