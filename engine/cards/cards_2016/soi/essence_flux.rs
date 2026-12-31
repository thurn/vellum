// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Flux {U}
//! Instant
//!
//! Exile target creature you control, then return that card to the battlefield under its owner's
//! control. If it's a Spirit, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceFlux
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
            if_then(
                Condition::Is(those(), Filter::Subtype(Subtype::Spirit)),
                &add_counters(those(), CounterKind::PlusOne, 1),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLUX: &str = Card::EssenceFlux;
    const SPIRIT: &str = Card::MausoleumWanderer;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Essence Flux puts a counter on a returned Spirit but not on another creature",
        )
        .interaction(&[SPIRIT])
        .hand(P0, &[FLUX, FLUX])
        .battlefield(P0, &[SPIRIT, BEARS, Card::Island, Card::Island])
        .actions(&[
            ME.casts(FLUX),
            ME.targets(SPIRIT),
            Resolve,
            ME.counters(SPIRIT, CounterKind::PlusOne, 1),
            ME.casts(FLUX),
            ME.targets(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 0),
            ME.controls(BEARS, 1),
        ]),
        Scenario::new("Essence Flux returns a stolen creature to its owner")
            .interaction(&[Card::ActOfTreason])
            .hand(P0, &[Card::ActOfTreason, FLUX])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Mountain, Card::Island],
            )
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                Resolve,
                ME.controls(BEARS, 1),
                ME.casts(FLUX),
                Resolve,
                ME.controls(BEARS, 0),
                THEM.controls(BEARS, 1),
            ]),
        Scenario::new("Essence Flux adds a counter to Abuelo, a Spirit, but not to Memnite")
            .interaction(&[Card::AbueloAncestralEcho, Card::Memnite])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Memnite,
                    Card::AbueloAncestralEcho,
                ],
            )
            .hand(P0, &[Card::EssenceFlux, Card::EssenceFlux])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::EssenceFlux),
                Action::choose(P0, DecisionKind::Target, Card::Memnite),
                Action::pass(P0),
                Action::cast(P0, Card::EssenceFlux),
                Action::choose(P0, DecisionKind::Target, Card::AbueloAncestralEcho),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::Memnite,
                    kind: CounterKind::PlusOne,
                    count: 0,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::AbueloAncestralEcho,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
            ]),
    ];
}
