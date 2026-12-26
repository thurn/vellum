// Generated from the card store by `just card header`: notes go below the end marker.
//! Tome of Legends {2}
//! Artifact — Book
//!
//! This artifact enters with a page counter on it.
//! Whenever your commander enters or attacks, put a page counter on this artifact.
//! {1}, {T}, Remove a page counter from this artifact: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const COMMANDER_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Commander,
        Filter::Owned(&Players::You),
    ])),
);
const COMMANDER_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Commander,
        Filter::Owned(&Players::You),
    ])),
);
const COMMANDER_ENTERS_OR_ATTACKS: Trigger = COMMANDER_ENTERS.also(&COMMANDER_ATTACKS);

pub static CARD: CardDef = Printed::TomeOfLegends
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Page,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&COMMANDER_ENTERS_OR_ATTACKS).effect(&add_counters(
            this(),
            CounterKind::Page,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Page)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
