// Generated from the card store by `just card header`: notes go below the end marker.
//! Oran-Rief Hydra {4}{G}{G}
//! Creature — Hydra, 5/5
//!
//! Trample
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on this creature. If that
//! land is a Forest, put two +1/+1 counters on this creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OranRiefHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
        .landfall()
        .effect(&if_else(
            Condition::Is(that_card(), Filter::Subtype(Subtype::Forest)),
            &add_counters(this(), CounterKind::PlusOne, 2),
            &add_counters(this(), CounterKind::PlusOne, 1),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Land))])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
