// Generated from the card store by `just card header`: notes go below the end marker.
//! Oriq Loremage {2}{B}{B}
//! Creature — Human Warlock, 3/3
//!
//! {T}: Search your library for a card, put it into your graveyard, then shuffle. If it's an
//! instant or sorcery card, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 48151f5185b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OriqLoremage
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        search(you(), Filter::Any, Found::IntoGraveyard),
        if_then(
            Condition::Is(
                those(),
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ),
            &add_counters(this(), CounterKind::PlusOne, 1),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (2, Reference::Name)])])
    .card();
