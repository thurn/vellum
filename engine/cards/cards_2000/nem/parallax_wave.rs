// Generated from the card store by `just card header`: notes go below the end marker.
//! Parallax Wave {2}{W}{W}
//! Enchantment
//!
//! Fading 5 (This enchantment enters with five fade counters on it. At the beginning of your
//! upkeep, remove a fade counter from it. If you can't, sacrifice it.)
//! Remove a fade counter from this enchantment: Exile target creature.
//! When this enchantment leaves the battlefield, each player returns to the battlefield all cards
//! they own exiled with it.
// End of the generated card header.

use crate::prelude::*;

/// "Each player returns to the battlefield all cards they own exiled with it": the cards owned
/// by any player among those exiled with this enchantment, each of which returns under its
/// owner's control.
static RETURN_OWN: Effect = Effect::OwnersPut(&return_to_battlefield(Objects::Matching(
    &Objects::ExiledWithThis,
    Filter::Owned(&Players::EachPlayer),
)));

pub static CARD: CardDef = Printed::ParallaxWave
    .abilities(&[
        Ability::fading(5),
        Ability::fading_upkeep(),
        Ability::activated(Cost::part(&CostPart::remove(CounterKind::Fade)))
            .effect(&exile_linked(target()))
            .target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::LEAVES).effect(&RETURN_OWN),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAVE: &str = Card::ParallaxWave;

    pub const SCENARIOS: &[Scenario] = &[
        // Each creature exiled with the Wave returns under its owner's control when the Wave
        // leaves, including the one the Wave's controller exiled from the opponent.
        Scenario::new("Parallax Wave leaving returns every creature it exiled to its owner")
            .hand(P0, &[WAVE])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Prop::Flier,
                ],
            )
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Prop::Vanilla],
            )
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(WAVE),
                Resolve,
                ME.counters(WAVE, CounterKind::Fade, 5),
                ME.activates(WAVE, 2),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(WAVE, 2),
                Resolve,
                ME.counters(WAVE, CounterKind::Fade, 3),
                THEM.controls(Prop::Vanilla, 0),
                ME.controls(Prop::Flier, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Removal),
                Resolve,
                ME.has(Zone::Hand, WAVE, 1),
                stack(1),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 1),
            ]),
        Scenario::new("Parallax Wave returns itself but not the creature it exiled first")
            .interaction(&[Card::Opalescence, Card::SilvercoatLion])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Opalescence,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::ParallaxWave])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::SilvercoatLion])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::ParallaxWave),
                Action::activate(P0, Card::ParallaxWave, 2),
                Action::choose(P0, DecisionKind::Target, Card::SilvercoatLion),
                Action::activate(P0, Card::ParallaxWave, 2),
                Action::choose(P0, DecisionKind::Target, Card::ParallaxWave),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ParallaxWave,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::ParallaxWave,
                    kind: CounterKind::Fade,
                    count: 5,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Silvercoat Lion"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Silvercoat Lion"),
                    count: 1,
                }),
            ]),
    ];
}
