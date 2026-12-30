// Generated from the card store by `just card header`: notes go below the end marker.
//! Jar of Eyeballs {3}
//! Artifact
//!
//! Whenever a creature you control dies, put two eyeball counters on this artifact.
//! {3}, {T}, Remove all eyeball counters from this artifact: Look at the top X cards of your
//! library, where X is the number of eyeball counters removed this way. Put one of them into your
//! hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::JarOfEyeballs
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Eyeball, 2)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::remove_all(CounterKind::Eyeball)],
        ))
        .where_x()
        .effect(&dig_looking(
            you(),
            Amount::Paid(PaidAmount::CountersPaid),
            taken_into_hand(1),
            LibraryRest::Bottom(LibraryOrder::Any),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
