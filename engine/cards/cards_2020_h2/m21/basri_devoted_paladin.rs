// Generated from the card store by `just card header`: notes go below the end marker.
//! Basri, Devoted Paladin {4}{W}{W}
//! Legendary Planeswalker — Basri, loyalty 4
//!
//! +1: Put a +1/+1 counter on up to one target creature. It gains vigilance until end of turn.
//! −1: Whenever a creature attacks this turn, put a +1/+1 counter on it.
//! −6: Creatures you control get +2/+2 and gain flying until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasriDevotedPaladin
    .abilities(&[
        Ability::loyalty(1)
            .target(&TargetSpec::creature().optional())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::VIGILANCE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::loyalty(-1).effect(&grant_trigger(3)),
        Ability::loyalty(-6).effect(&modify(
            permanents(creature_you_control()),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::A(creature()))
                .until(Duration::EndOfTurn),
        )
        .effect(&add_counters(that_card(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BASRI: &str = Card::BasriDevotedPaladin;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Basri puts a counter on the attacker before blockers are chosen")
            .battlefield(P0, &[BASRI, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.activates(BASRI, 1),
                Resolve,
                ME.has_loyalty(BASRI, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.pt(Prop::Vanilla, 3, 2),
            ]),
        Scenario::new("A creature cast after Basri's last ability resolves gets no bonus")
            .permanents(
                P0,
                const { &[Permanent::new(BASRI).counters(CounterKind::Loyalty, 6)] },
            )
            .battlefield(P0, &[Prop::GreenCreature, Card::Island, Card::Island])
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                ME.activates(BASRI, 2),
                Resolve,
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.pt(Prop::GreenCreature, 4, 4),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
    ];
}
