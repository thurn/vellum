// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquastrand Spider {1}{G}
//! Creature — Spider Mutant, 0/0
//!
//! Graft 2 (This creature enters with two +1/+1 counters on it. Whenever another creature enters,
//! you may move a +1/+1 counter from this creature onto it.)
//! {G}: Target creature with a +1/+1 counter on it gains reach until end of turn. (It can block
//! creatures with flying.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AquastrandSpider
    .abilities(&[
        Ability::graft(2),
        Ability::graft_move(),
        Ability::activated(Cost::mana(mana("{G}")))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                with_counter(CounterKind::PlusOne),
            ])))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::REACH)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIDER: &str = Card::AquastrandSpider;
    const BEAR: &str = Prop::GreenCreature;
    const FORESTS: &[&str] = &[Card::Forest; 5];

    pub const SCENARIOS: &[Scenario] = &[
        // The reach lasts until end of turn: in the opponent's turn the creature can block the
        // ground attacker but not the flier, so it is asked no question of which to block.
        Scenario::new("Aquastrand Spider moves a counter onto an entering creature")
            .hand(P0, &[SPIDER, BEAR])
            .battlefield(P0, FORESTS)
            .battlefield(P1, &[Prop::Flier, Prop::Vanilla])
            .actions(&[
                ME.casts(SPIDER),
                Resolve,
                ME.counters(SPIDER, CounterKind::PlusOne, 2),
                ME.casts(BEAR),
                Resolve,
                Resolve,
                ME.yes(),
                ME.pt(SPIDER, 1, 1),
                ME.pt(BEAR, 3, 3),
                ME.activates(SPIDER, 2),
                ME.targets(BEAR),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Flier),
                THEM.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, BEAR),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::EndOfCombat),
                THEM.controls(Prop::Vanilla, 0),
                ME.life(17),
            ]),
        Scenario::new("Aquastrand Spider declines to move a counter onto an opponent's creature")
            .hand(P0, &[SPIDER])
            .battlefield(P0, FORESTS)
            .hand(P1, &[BEAR])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(SPIDER),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BEAR),
                Resolve,
                Resolve,
                ME.no(),
                ME.pt(SPIDER, 2, 2),
                THEM.pt(BEAR, 2, 2),
            ]),
        Scenario::new("Aquastrand Spider can move its last counter")
            .permanents(
                P0,
                &[Permanent::new(SPIDER).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P0, &[Card::Forest; 2])
            .hand(P0, &[BEAR])
            .actions(&[
                ME.casts(BEAR),
                Resolve,
                stack(1),
                Resolve,
                ME.yes(),
                ME.pt(BEAR, 3, 3),
                ME.has(Zone::Graveyard, SPIDER, 1),
            ]),
        Scenario::new("Aquastrand Spider without counters does not trigger graft")
            .interaction(&[Card::GaeasAnthem])
            .battlefield(P0, &[SPIDER, Card::GaeasAnthem, Card::Forest, Card::Forest])
            .hand(P0, &[BEAR])
            .actions(&[ME.casts(BEAR), Resolve, stack(0), ME.pt(SPIDER, 1, 1)]),
    ];
}
