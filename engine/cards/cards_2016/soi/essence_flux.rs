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
        Scenario::new("Essence Flux puts a counter on a returned Spirit but not on another creature")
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
    ];
}
