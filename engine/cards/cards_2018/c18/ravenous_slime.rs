// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Slime {2}{G}
//! Creature — Ooze, 1/1
//!
//! This creature can't be blocked by creatures with power 2 or less.
//! If a creature an opponent controls would die, instead exile it and put a number of +1/+1
//! counters equal to that creature's power on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DYING: Filter = Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]);

pub static CARD: CardDef = Printed::RavenousSlime
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::replacing(&Replacement::exiles_dying(&DYING)).effect(&Effect::AddCounters {
            objects: this(),
            kind: CounterKind::PlusOne,
            count: Amount::Power(Objects::Carried),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLIME: &str = Card::RavenousSlime;
    const BOLT: &str = Card::LightningBolt;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        // Prop::Flier is a 3/1 with two +1/+1 counters: its power as it last was, 5.
        Scenario::new("Ravenous Slime grows by the power an opponent's creature had")
            .interaction(&[Card::DoomBlade])
            .battlefield(P0, &[SLIME, Card::Swamp, Card::Swamp])
            .permanents(
                P1,
                &[Permanent::new(Prop::Flier).counters(CounterKind::PlusOne, 2)],
            )
            .hand(P0, &[Card::DoomBlade])
            .actions(&[
                ME.casts(Card::DoomBlade),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.has(Zone::Exile, Prop::Flier, 1),
                ME.counters(SLIME, CounterKind::PlusOne, 5),
                stack(0),
            ]),
        // P1 controls the Slime, whose opponents are P0's: your own creatures die as usual.
        Scenario::new("each of several deaths counts, and only of an opponent's creatures")
            .interaction(&[Card::Pyroclasm])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, Prop::Vanilla, Prop::Flier])
            .battlefield(P1, &[Card::GrizzlyBears])
            .permanents(
                P1,
                &[Permanent::new(SLIME).counters(CounterKind::PlusOne, 4)],
            )
            .hand(P0, &[Card::Pyroclasm])
            .actions(&[
                ME.casts(Card::Pyroclasm),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.has(Zone::Exile, Prop::Flier, 1),
                THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
                // Its four counters, and the power of a 2/1 and of a 3/1.
                THEM.counters(SLIME, CounterKind::PlusOne, 9),
            ]),
        // A ruling: "If Ravenous Slime dies at the same time as an opponent's creatures, the
        // opponent's creatures are exiled."
        Scenario::new("creatures that die with Ravenous Slime are exiled")
            .interaction(&[Card::DayOfJudgment])
            .battlefield(
                P0,
                &[
                    SLIME,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::DayOfJudgment])
            .actions(&[
                ME.casts(Card::DayOfJudgment),
                Resolve,
                ME.has(Zone::Graveyard, SLIME, 1),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
        // A ruling: with two Slimes, the creature's controller chooses which exiles it, and only that
        // one grows.
        Scenario::new("only one of two Ravenous Slimes grows for one creature")
            .interaction(&[BOLT])
            .battlefield(P0, &[MOUNTAIN, SLIME, SLIME])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.picks(SLIME),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                ME.counters(SLIME, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("a creature with power 2 can't block Ravenous Slime")
            .battlefield(P0, &[SLIME])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(SLIME),
                advance_to(1, TurnStep::End),
                THEM.life(19),
            ]),
        Scenario::new("a creature with power 3 can block Ravenous Slime")
            .battlefield(P0, &[SLIME])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.attacks_with(SLIME),
                THEM.chooses(DecisionKind::Blocker, Prop::Flier),
                advance_to(1, TurnStep::End),
                THEM.life(20),
                ME.has(Zone::Graveyard, SLIME, 1),
            ]),
    ];
}
