// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Veil {1}{U}
//! Enchantment
//!
//! Whenever a creature you control attacks, it phases out at end of combat. (While it's phased out,
//! it's treated as though it doesn't exist. It phases in before you untap during your next untap
//! step.)
// End of the generated card header.
// Provisional (unread 600553b55dfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TeferisVeil
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&delay_with(1, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&phase_out(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
