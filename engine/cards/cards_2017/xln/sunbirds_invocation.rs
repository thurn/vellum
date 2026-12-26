// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunbird's Invocation {5}{R}
//! Enchantment
//!
//! Whenever you cast a spell from your hand, reveal the top X cards of your library, where X is
//! that spell's mana value. You may cast a spell with mana value X or less from among cards
//! revealed this way without paying its mana cost. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunbirdsInvocation
    .abilities(&[
        Ability::triggered(&Trigger::casts_from(Players::You, Filter::Any, Zone::Hand)).effect(
            &dig_reveal_may_cast_free_at_most(
                you(),
                Amount::ManaValue(Objects::TriggeredOn),
                &Amount::ManaValue(Objects::TriggeredOn),
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUNBIRD: &str = Card::SunbirdsInvocation;
    const GIANT: &str = Card::HillGiant;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sunbird's Invocation casts a revealed card with mana value X for free")
                .interaction(&[GIANT])
                .battlefield(
                    P0,
                    &[
                        SUNBIRD,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[GIANT])
                .library(
                    P0,
                    &[BEARS, GIANT, Card::Forest, Card::Island, Card::Plains],
                )
                .actions(&[
                    ME.casts(GIANT),
                    Resolve,
                    ME.chooses(DecisionKind::CastOffer, GIANT),
                    Resolve,
                    Resolve,
                    ME.controls(GIANT, 2),
                    ME.has(Zone::Library, BEARS, 1),
                ]),
        ];
}
