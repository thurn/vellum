// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowling Geistcatcher {3}{B}
//! Creature — Human Rogue, 2/4
//!
//! Whenever you sacrifice another creature, exile it. If that creature was a token, put a +1/+1
//! counter on this creature.
//! When this creature leaves the battlefield, return each card exiled with it to the battlefield
//! under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ProwlingGeistcatcher
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&sequence(&[
            exile_linked(that_card_from_your_graveyard()),
            if_then(
                Condition::Token(Objects::TriggeredOn),
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&put_onto_battlefield(&PutOnto {
            objects: matching(&Objects::ExiledWithThis, Filter::Any),
            under: Some(you()),
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .wordings(&[
        Wording::of(0).refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Creature)),
        ]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CATCHER: &str = Card::ProwlingGeistcatcher;
    const ALTAR: &str = Card::AshnodsAltar;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Prowling Geistcatcher exiles a sacrificed card and counts a token")
                .interaction(&[Card::AshnodsAltar, Card::RaiseTheAlarm])
                .battlefield(P0, &[CATCHER, ALTAR, BEARS])
                .permanents(P0, &[Permanent::token("Soldier Token")])
                .hand(P0, &[Card::RaiseTheAlarm])
                .actions(&[
                    ME.activates(ALTAR, 0),
                    ME.picks(BEARS),
                    Resolve,
                    ME.has(Zone::Exile, BEARS, 1),
                    ME.counters(CATCHER, CounterKind::PlusOne, 0),
                    ME.activates(ALTAR, 0),
                    ME.picks("Soldier Token"),
                    Resolve,
                    ME.counters(CATCHER, CounterKind::PlusOne, 1),
                ]),
        ];
}
