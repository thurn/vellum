// Generated from the card store by `just card header`: notes go below the end marker.
//! Koya, Death from Above {2}{W}
//! Legendary Creature — Mutant Ninja Bird, 2/1
//!
//! Flying
//! When Koya enters, exile up to one other target creature. At the beginning of the next end step,
//! you may pay {3}{B}. If you don't, return that card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KoyaDeathFromAbove
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[exile(target()), delay_with(1, those())])).target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                may_pay_cost(you(), Cost::of(mana("{3}{B}"), &[])),
                if_then(
                    Condition::Not(&Condition::Did),
                    &return_to_battlefield(carried_object()),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KOYA: &str = Card::KoyaDeathFromAbove;

    const EXILES: Scenario = Scenario::new("")
        .interaction(&[Card::LightningBolt])
        .hand(P0, &[KOYA, Card::LightningBolt])
        .battlefield(
            P0,
            &[
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Swamp,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Mountain,
            ],
        )
        .battlefield(P1, &[Prop::Vanilla]);

    pub const SCENARIOS: &[Scenario] = &[
        EXILES
            .titled("Koya's unpaid exile returns the creature to its owner")
            .actions(&[
                ME.casts(KOYA),
                Resolve,
                ME.target_count(1),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.no(),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        EXILES
            .titled("Koya's payment is still offered after Koya has died")
            .actions(&[
                ME.casts(KOYA),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(KOYA),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.yes(),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
    ];
}
