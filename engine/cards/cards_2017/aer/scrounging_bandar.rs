// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrounging Bandar {1}{G}
//! Creature — Cat Monkey, 0/0
//!
//! This creature enters with two +1/+1 counters on it.
//! At the beginning of your upkeep, you may move any number of +1/+1 counters from this creature
//! onto another target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScroungingBandar
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature().other())
            .effect(&may(
                you(),
                &move_any_number_counters(this(), target(), CounterKind::PlusOne),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BANDAR: &str = "Scrounging Bandar";
    const BEARS: &str = "Grizzly Bears";
    const SCALES: &str = "Hardened Scales";
    const BOLT: &str = "Lightning Bolt";
    const MOUNTAIN: &str = "Mountain";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("moves one of two +1/+1 counters onto another creature")
            .permanents(
                P0,
                &[
                    Permanent::new(BANDAR).counters(CounterKind::PlusOne, 2),
                    Permanent::new(BEARS),
                ],
            )
            .at(2, P1, TurnStep::End)
            .actions(&[
                ME.yes(),
                ME.chooses_number(1),
                ME.counters(BANDAR, CounterKind::PlusOne, 1),
                ME.counters(BEARS, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("choosing zero moves no counters")
            .permanents(
                P0,
                &[
                    Permanent::new(BANDAR).counters(CounterKind::PlusOne, 2),
                    Permanent::new(BEARS),
                ],
            )
            .at(2, P1, TurnStep::End)
            .actions(&[
                ME.yes(),
                ME.chooses_number(0),
                ME.counters(BANDAR, CounterKind::PlusOne, 2),
                ME.counters(BEARS, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("moves a counter onto an opponent's creature")
            .permanents(
                P0,
                &[Permanent::new(BANDAR).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P1, &[BEARS])
            .at(2, P1, TurnStep::End)
            .actions(&[
                ME.yes(),
                ME.chooses_number(2),
                ME.has(Zone::Graveyard, BANDAR, 1),
                THEM.counters(BEARS, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("moves nothing if Scrounging Bandar leaves before resolution")
            .interaction(&[BOLT])
            .permanents(
                P0,
                &[
                    Permanent::new(BANDAR).counters(CounterKind::PlusOne, 2),
                    Permanent::new(BEARS),
                ],
            )
            .hand(P1, &[BOLT])
            .battlefield(P1, &[MOUNTAIN])
            .at(2, P1, TurnStep::End)
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(BANDAR),
                ME.has(Zone::Graveyard, BANDAR, 1),
                ME.counters(BEARS, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("a replacement effect increases counters placed on the recipient")
            .interaction(&[SCALES])
            .permanents(
                P0,
                &[
                    Permanent::new(BANDAR).counters(CounterKind::PlusOne, 2),
                    Permanent::new(BEARS),
                    Permanent::new(SCALES),
                ],
            )
            .at(2, P1, TurnStep::End)
            .actions(&[
                ME.yes(),
                ME.chooses_number(1),
                ME.counters(BANDAR, CounterKind::PlusOne, 1),
                ME.counters(BEARS, CounterKind::PlusOne, 2),
            ]),
    ];
}
