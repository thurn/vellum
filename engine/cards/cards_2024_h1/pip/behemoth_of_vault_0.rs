// Generated from the card store by `just card header`: notes go below the end marker.
//! Behemoth of Vault 0 {6}
//! Artifact Creature — Robot, 6/6
//!
//! Trample
//! When this creature enters, you get {E}{E}{E}{E} (four energy counters).
//! When this creature dies, you may pay an amount of {E} equal to target nonland permanent's mana
//! value. When you do, destroy that permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_PERMANENT: Objects = target();

pub static CARD: CardDef = Printed::BehemothOfVault0
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 4)),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::permanent(nonland()))
            .effect(&sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::PayCountersFor(
                            CounterKind::Energy,
                            &Amount::ManaValue(target()),
                        )],
                    ),
                ),
                reflexive_carrying_objects(Condition::Did, 2, &THAT_PERMANENT),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&destroy(Objects::Carried)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Permanent))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEHEMOTH: &str = Card::BehemothOfVault0;
    const BEARS: &str = Prop::GreenCreature;
    const BOLT: &str = Card::LightningBolt;

    const fn dies(name: &'static str, energy: &'static [Counters]) -> Scenario {
        Scenario::new(name)
            .interaction(&[BOLT, Card::Murder])
            .player_counters(P0, energy)
            .hand(P0, &[Card::Murder, BOLT])
            .battlefield(
                P0,
                &[
                    BEHEMOTH,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[BEARS, Card::HillGiant])
    }

    pub const SCENARIOS: &[Scenario] = &[
        dies(
            "Behemoth's controller pays energy equal to the target's mana value to destroy it",
            &[Counters {
                kind: CounterKind::Energy,
                count: 4,
            }],
        )
        .actions(&[
            ME.casts(Card::Murder),
            ME.targets(BEHEMOTH),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            ME.yes(),
            Resolve,
            THEM.controls(BEARS, 0),
            ME.player_counters(CounterKind::Energy, 2),
        ]),
        dies(
            "a player with too little energy for Behemoth's target isn't asked to pay",
            &[Counters {
                kind: CounterKind::Energy,
                count: 1,
            }],
        )
        .actions(&[
            ME.casts(Card::Murder),
            ME.targets(BEHEMOTH),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.player_counters(CounterKind::Energy, 1),
        ]),
        dies(
            "Behemoth's target leaving before the trigger resolves costs no energy",
            &[Counters {
                kind: CounterKind::Energy,
                count: 4,
            }],
        )
        .actions(&[
            ME.casts(Card::Murder),
            ME.targets(BEHEMOTH),
            Resolve,
            ME.targets(BEARS),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 0),
            ME.player_counters(CounterKind::Energy, 4),
        ]),
        Scenario::new("a target with mana value 0 is destroyed by paying no energy")
            .interaction(&[Card::Murder])
            .hand(P0, &[Card::Murder])
            .battlefield(P0, &[BEHEMOTH, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Card::Ornithopter])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(BEHEMOTH),
                Resolve,
                Resolve,
                ME.yes(),
                Resolve,
                THEM.controls(Card::Ornithopter, 0),
            ]),
    ];
}
