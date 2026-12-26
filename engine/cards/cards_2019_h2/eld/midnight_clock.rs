// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Clock {2}{U}
//! Artifact
//!
//! {T}: Add {U}.
//! {2}{U}: Put an hour counter on this artifact.
//! At the beginning of each upkeep, put an hour counter on this artifact.
//! When the twelfth hour counter is put on this artifact, shuffle your hand and graveyard into your
//! library, then draw seven cards. Exile this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightClock
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::mana(mana("{2}{U}"))).effect(&add_counters(
            this(),
            CounterKind::Hour,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&add_counters(this(), CounterKind::Hour, 1)),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Hour,
            12,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            shuffle_into(
                you(),
                Objects::CardsIn {
                    players: &you(),
                    zones: &[Zone::Hand, Zone::Graveyard],
                },
            ),
            draw(you(), 7),
            exile(this()),
        ])),
    ])
    .wordings(&[Wording::of(3).joined(&[Join::Then, Join::Stop])])
    .card();
