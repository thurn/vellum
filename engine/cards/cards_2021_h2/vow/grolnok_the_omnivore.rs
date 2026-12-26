// Generated from the card store by `just card header`: notes go below the end marker.
//! Grolnok, the Omnivore {2}{G}{U}
//! Legendary Creature — Frog, 3/3
//!
//! Whenever a Frog you control attacks, mill three cards.
//! Whenever a permanent card is put into your graveyard from your library, exile it with a croak
//! counter on it.
//! You may play lands and cast spells from among cards you own in exile with croak counters on
//! them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FROG_ATTACKS: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Frog),
        Filter::Whose(&Players::You),
    ])),
);

const MILLED: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Library),
    },
    vellum_card::Subject::A(Filter::Types(Types::PERMANENT)),
)
.whose(you());

pub static CARD: CardDef = Printed::GrolnokTheOmnivore
    .abilities(&[
        Ability::triggered(&FROG_ATTACKS).effect(&mill(you(), 3)),
        Ability::triggered(&MILLED).effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            add_counters(those(), CounterKind::Croak, 1),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayFromExile {
                cards: Filter::All(&[
                    Filter::Owned(&Players::You),
                    with_counter(CounterKind::Croak),
                ]),
                any_mana: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
