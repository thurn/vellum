// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulherder {1}{W}{U}
//! Creature — Spirit, 1/1
//!
//! Whenever a creature is exiled from the battlefield, put a +1/+1 counter on this creature.
//! At the beginning of your end step, you may exile another target creature you control, then
//! return that card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::Soulherder
    .abilities(&[
        Ability::triggered(&Trigger::exiled_from_battlefield(Subject::A(creature())))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(TargetKind::Permanent, creature_you_control()).other())
            .effect(&may(
                you(),
                &sequence(&[
                    exile(target()),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
            )),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then]).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SOULHERDER: &str = Card::Soulherder;
    const BEARS: &str = Prop::GreenCreature;
    const SAMBAR: &str = Prop::Vanilla;
    const SWORDS: &str = Card::SwordsToPlowshares;
    const SETTLE: &str = Card::SettleTheWreckage;
    const ALARM: &str = Card::RaiseTheAlarm;
    const BOLT: &str = Card::LightningBolt;
    const SOLDIER: &str = "Soldier Token";
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two creatures exiled together put two counters on Soulherder")
            .interaction(&[SETTLE])
            .battlefield(P0, &[SOULHERDER, BEARS, BEARS])
            .battlefield(P1, &[PLAINS, PLAINS, PLAINS, PLAINS])
            .hand(P1, &[SETTLE])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(BEARS),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                THEM.casts(SETTLE),
                THEM.targets_player(ME),
                Resolve,
                ME.no(),
                ME.has(Zone::Exile, BEARS, 2),
                advance_to(1, TurnStep::PostcombatMain),
                ME.pt(SOULHERDER, 3, 3),
            ]),
        Scenario::new("a creature an opponent controls counts when it is exiled")
            .interaction(&[SWORDS])
            .battlefield(P0, &[SOULHERDER, PLAINS])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[SWORDS])
            .actions(&[
                ME.casts(SWORDS),
                ME.targets(BEARS),
                Resolve,
                stack(1),
                Resolve,
                ME.counters(SOULHERDER, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("a creature token counts when it is exiled")
            .interaction(&[SWORDS, ALARM])
            .battlefield(P0, &[SOULHERDER, PLAINS, PLAINS, PLAINS])
            .hand(P0, &[SWORDS, ALARM])
            .actions(&[
                ME.casts(ALARM),
                Resolve,
                ME.casts(SWORDS),
                ME.targets(SOLDIER),
                Resolve,
                ME.controls(SOLDIER, 1),
                stack(1),
                Resolve,
                ME.counters(SOULHERDER, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("a creature that dies is not exiled")
            .interaction(&[BOLT])
            .battlefield(P0, &[SOULHERDER, Card::Mountain])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                stack(0),
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.pt(SOULHERDER, 1, 1),
            ]),
        Scenario::new("the creature exiled at the end step returns and leaves a counter")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[SOULHERDER, BEARS, SAMBAR])
            .actions(&[
                ME.targets(BEARS),
                Resolve,
                ME.yes(),
                ME.controls(BEARS, 1),
                stack(1),
                Resolve,
                ME.pt(SOULHERDER, 2, 2),
            ]),
    ];
}
