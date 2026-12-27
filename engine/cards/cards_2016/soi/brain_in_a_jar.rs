// Generated from the card store by `just card header`: notes go below the end marker.
//! Brain in a Jar {2}
//! Artifact
//!
//! {1}, {T}: Put a charge counter on this artifact, then you may cast an instant or sorcery spell
//! with mana value equal to the number of charge counters on this artifact from your hand without
//! paying its mana cost.
//! {3}, {T}, Remove X charge counters from this artifact: Scry X.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of charge counters on this artifact", as it is or last was.
const CHARGES: Amount = Amount::Counters(Objects::This, CounterKind::Charge);

pub static CARD: CardDef = Printed::BrainInAJar
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            add_counters(this(), CounterKind::Charge, 1),
            may_cast_on(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                &CastTerms::FREE.spells(&Filter::All(&[
                    instant_or_sorcery(),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::Equal,
                        StatValue::Amount(&CHARGES),
                    ),
                ])),
            ),
        ])),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::remove_x(CounterKind::Charge)],
        ))
        .effect(&Effect::Scry {
            player: you(),
            count: Amount::X,
        }),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JAR: &str = Card::BrainInAJar;
    const BOLT: &str = Card::LightningBolt;
    const COUNTER: &str = Card::Counterspell;
    const AXE: &str = Card::LightningAxe;
    const SHATTER: &str = Card::Shatter;
    const BEARS: &str = Card::GrizzlyBears;
    const MOUNTAIN: &str = Card::Mountain;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the new counter lets a spell of mana value 1 be cast free")
            .interaction(&[BOLT])
            .battlefield(P0, &[JAR, ISLAND])
            .hand(P0, &[BOLT, COUNTER])
            .actions(&[
                ME.activates(JAR, 0),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.counters(JAR, CounterKind::Charge, 1),
                ME.has(Zone::Hand, COUNTER, 1),
            ]),
        Scenario::new("a mandatory additional cost is paid for the free spell")
            .interaction(&[AXE])
            .battlefield(P0, &[JAR, ISLAND])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[AXE, MOUNTAIN, ISLAND])
            .actions(&[
                ME.activates(JAR, 0),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, AXE),
                ME.picks(MOUNTAIN),
                ME.has(Zone::Graveyard, MOUNTAIN, 1),
                THEM.controls(BEARS, 0),
            ]),
        Scenario::new("a jar destroyed in response is read with the counters it had")
            .interaction(&[BOLT, SHATTER])
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
            .permanents(P0, &[Permanent::new(JAR).counters(CounterKind::Charge, 1)])
            .battlefield(P0, &[ISLAND])
            .hand(P0, &[BOLT])
            .hand(P1, &[SHATTER])
            .actions(&[
                ME.activates(JAR, 0),
                THEM.casts(SHATTER),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("removing X charge counters scries X")
            .permanents(P0, &[Permanent::new(JAR).counters(CounterKind::Charge, 2)])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .library(P0, &[ISLAND, MOUNTAIN, ISLAND])
            .actions(&[ME.activates(JAR, 1), ME.x(2), Resolve]),
        Scenario::new("an empty hand offers nothing")
            .battlefield(P0, &[JAR, ISLAND])
            .actions(&[
                ME.activates(JAR, 0),
                Resolve,
                ME.counters(JAR, CounterKind::Charge, 1),
            ]),
        Scenario::new("a new jar destroyed in response has no counter for a spell of mana value 1")
            .interaction(&[BOLT, SHATTER])
            .battlefield(P0, &[JAR, ISLAND])
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
            .hand(P0, &[BOLT])
            .hand(P1, &[SHATTER])
            .actions(&[
                ME.activates(JAR, 0),
                THEM.casts(SHATTER),
                Resolve,
                ME.has(Zone::Hand, BOLT, 1),
                THEM.life(20),
            ]),
    ];
}
