// Generated from the card store by `just card header`: notes go below the end marker.
//! Astarion's Thirst {3}{B}
//! Instant
//!
//! Exile target creature. Put X +1/+1 counters on a commander creature you control, where X is the
//! power of the creature exiled this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AstarionsThirst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            sequence(&[
                choose(
                    you(),
                    cards_in(
                        Zone::Battlefield,
                        &you(),
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Commander]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Power(nth_target(0)),
                },
            ]),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIRST: &str = Card::AstarionsThirst;
    const SWAMP: &str = Card::Swamp;
    const MOUNTAIN: &str = Card::Mountain;
    const TREASON: &str = Card::ActOfTreason;
    const RAGAVAN: &str = Card::RagavanNimblePilferer;
    const GIANT: &str = Card::HillGiant;
    const ISAMARU: &str = Card::IsamaruHoundOfKonda;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Astarion's Thirst can put its counters on a commander you have stolen")
                .interaction(&[TREASON, RAGAVAN])
                .format(GameFormat::Commander)
                .at(1, P0, TurnStep::PrecombatMain)
                .command_zone(P0, &[ISAMARU])
                .commander(P1, RAGAVAN)
                .battlefield(P1, &[RAGAVAN, GIANT])
                .battlefield(
                    P0,
                    &[SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN],
                )
                .hand(P0, &[TREASON, THIRST])
                .actions(&[
                    ME.casts(TREASON),
                    ME.targets(RAGAVAN),
                    Resolve,
                    ME.casts(THIRST),
                    ME.targets(GIANT),
                    Resolve,
                    ME.counters(RAGAVAN, CounterKind::PlusOne, 3),
                ]),
        ];
}
