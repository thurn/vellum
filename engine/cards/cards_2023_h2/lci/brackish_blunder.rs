// Generated from the card store by `just card header`: notes go below the end marker.
//! Brackish Blunder {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand. If it was tapped, create a Map token. (It's an
//! artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate
//! only as a sorcery.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MAP;

static RETURN: Effect = return_to_hand(target());

static RETURN_AND_MAP: Effect =
    sequence(&[return_to_hand(target()), create_tokens(you(), &MAP, 1)]);

/// The creature is asked about before it is returned, because a card in a hand is never
/// tapped. [CR 608.2h] says "the effect uses the object's last known information" of what has
/// left, which a condition on the returned card does not read.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub static CARD: CardDef = Printed::BrackishBlunder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Is(target(), Filter::Tapped),
            &RETURN_AND_MAP,
            &RETURN,
        ))])
    .card()
    .creating(&[&MAP]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::MAP;

    const FLIER: &str = Prop::Flier;

    const MAP_NAME: &str = MAP.name;

    /// A tapped creature is returned and its caster gets a Map. An untapped one gives none.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Brackish Blunder returns a tapped creature and creates a Map")
            .battlefield(P0, &[Card::Island, Card::Island])
            .hand(P0, &[Card::BrackishBlunder])
            .permanents(P1, &[Permanent::new(FLIER).tapped()])
            .actions(&[
                ME.casts(Card::BrackishBlunder),
                Resolve,
                THEM.controls(FLIER, 0),
                ME.controls(MAP_NAME, 1),
            ]),
        Scenario::new("Brackish Blunder returns an untapped creature and creates no Map")
            .battlefield(P0, &[Card::Island, Card::Island])
            .hand(P0, &[Card::BrackishBlunder])
            .battlefield(P1, &[FLIER])
            .actions(&[
                ME.casts(Card::BrackishBlunder),
                Resolve,
                THEM.controls(FLIER, 0),
                ME.controls(MAP_NAME, 0),
            ]),
    ];
}
