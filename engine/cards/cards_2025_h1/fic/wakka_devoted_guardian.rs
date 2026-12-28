// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakka, Devoted Guardian {2}{G}{W}
//! Legendary Creature — Human Warrior, 4/4
//!
//! Reach, trample
//! Whenever Wakka deals combat damage to a player, destroy up to one target artifact that player
//! controls and put a +1/+1 counter on Wakka.
//! Blitzball Captain — At the beginning of your end step, if a counter was put on Wakka this turn,
//! put a +1/+1 counter on each other creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakkaDevotedGuardian
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                    .that_player_controls(),
            )
            .effect(&sequence(&[
                destroy(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::ReceivedCounterThisTurn(this()))
            .effect(&add_counters(
                Objects::Other(&permanents(Filter::All(&[creature(), yours()]))),
                CounterKind::PlusOne,
                1,
            )),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(1, "Blitzball Captain")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAKKA: &str = Card::WakkaDevotedGuardian;
    const SCAR: &str = Card::Scar;
    const SWORDS: &str = Card::SwordsToPlowshares;
    const BLINK: &str = Card::Cloudshift;
    const GROUNDS: &str = Card::NestingGrounds;
    const GEV: &str = Card::GevScaledScorch;
    const BOLT: &str = Card::LightningBolt;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // An opponent puts the one counter of the turn, of another kind.
        Scenario::new("Blitzball Captain counts a -1/-1 counter an opponent put on Wakka")
            .interaction(&[SCAR])
            .battlefield(P0, &[WAKKA, BEARS])
            .battlefield(P1, &[Card::Mountain, Prop::Vanilla])
            .hand(P1, &[SCAR])
            .actions(&[
                THEM.casts(SCAR),
                THEM.targets(WAKKA),
                ME.pt(WAKKA, 3, 3),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.pt(BEARS, 3, 3),
                ME.pt(WAKKA, 3, 3),
                THEM.pt(Prop::Vanilla, 2, 1),
            ]),
        // The -1/-1 counter removes the +1/+1 counter and itself.
        Scenario::new("Blitzball Captain triggers though every counter on Wakka is gone")
            .interaction(&[SCAR])
            .battlefield(P0, &[WAKKA, BEARS])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[SCAR])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(WAKKA),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
                ME.counters(WAKKA, CounterKind::PlusOne, 1),
                ME.passes(),
                THEM.casts(SCAR),
                THEM.targets(WAKKA),
                ME.counters(WAKKA, CounterKind::PlusOne, 0),
                ME.counters(WAKKA, CounterKind::MinusOne, 0),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.pt(BEARS, 3, 3),
            ]),
        Scenario::new("Blitzball Captain resolves though Wakka was exiled in response")
            .interaction(&[SWORDS])
            .battlefield(P0, &[WAKKA, BEARS])
            .battlefield(P1, &[Card::Plains])
            .hand(P1, &[SWORDS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(WAKKA),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                stack(1),
                ME.passes(),
                THEM.casts(SWORDS),
                THEM.targets(WAKKA),
                // Nobody can do more, so Wakka's ability resolves next.
                Resolve,
                ME.controls(WAKKA, 0),
                ME.pt(BEARS, 3, 3),
            ]),
        // Gev gives a creature a counter as it enters for each opponent who lost life.
        Scenario::new("Blitzball Captain counts a counter Wakka entered with")
            .interaction(&[GEV, BOLT])
            .battlefield(
                P0,
                &[
                    GEV,
                    BEARS,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                ],
            )
            .hand(P0, &[BOLT, WAKKA])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(WAKKA),
                Resolve,
                ME.counters(WAKKA, CounterKind::PlusOne, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.pt(BEARS, 3, 3),
                ME.pt(WAKKA, 5, 5),
            ]),
        // To move a counter is to put it on the second permanent (see CR 122.5).
        Scenario::new("Blitzball Captain counts a counter moved onto Wakka")
            .interaction(&[GROUNDS])
            .battlefield(P0, &[WAKKA, GROUNDS, Card::Forest])
            .permanents(
                P0,
                &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.activates(GROUNDS, 1),
                ME.targets(BEARS),
                ME.targets(WAKKA),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 0),
                ME.counters(WAKKA, CounterKind::PlusOne, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.pt(BEARS, 3, 3),
            ]),
        // The Wakka who returned is another object, on which no counter was put.
        Scenario::new("Blitzball Captain asks nothing of the Wakka who left and returned")
            .interaction(&[BLINK])
            .battlefield(P0, &[WAKKA, BEARS, Card::Plains])
            .hand(P0, &[BLINK])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WAKKA),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.counters(WAKKA, CounterKind::PlusOne, 1),
                ME.casts(BLINK),
                ME.targets(WAKKA),
                Resolve,
                ME.pt(WAKKA, 4, 4),
                advance_to(2, TurnStep::Upkeep),
                ME.pt(BEARS, 2, 2),
            ]),
    ];
}
