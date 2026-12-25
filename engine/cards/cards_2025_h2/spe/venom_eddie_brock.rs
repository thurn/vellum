// Generated from the card store by `just card header`: notes go below the end marker.
//! Venom, Eddie Brock {4}{B}{B}
//! Legendary Creature — Symbiote Villain, 6/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever another creature dies, put a +1/+1 counter on Venom. If that creature was a Villain,
//! draw a card.
// End of the generated card header.
// Provisional (unread 86318db1db6e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomEddieBrock
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        if_then(
            Condition::Is(Objects::TriggeredOn, Filter::Subtype(Subtype::Villain)),
            &draw(you(), 1),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
