// Generated from the card store by `just card header`: notes go below the end marker.
//! Wondrous Crucible {7}
//! Artifact
//!
//! Permanents you control have ward {2}.
//! At the beginning of your end step, mill two cards, then exile a nonland card at random from your
//! graveyard. Copy it. You may cast the copy without paying its mana cost. (A copy of a permanent
//! spell becomes a token.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WondrousCrucible
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(yours()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            Effect::Mill {
                player: you(),
                count: Amount::Fixed(2),
            },
            choose_at_random(cards_in(Zone::Graveyard, &you(), nonland())),
            exile(those()),
            may_cast_copy_free(you(), those()),
        ])),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CRUCIBLE: &str = Card::WondrousCrucible;

    pub const SCENARIOS: &[Scenario] = &[
        // With only lands in the graveyard nothing is chosen, so the milled cards stay there.
        Scenario::new("Wondrous Crucible exiles nothing from a graveyard of lands")
            .battlefield(P0, &[CRUCIBLE])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Exile, Card::Island, 0),
                ME.has(Zone::Graveyard, Card::Island, 2),
            ]),
        Scenario::new("Wondrous Crucible exiles the one nonland card and casts a copy of it")
            .battlefield(P0, &[CRUCIBLE])
            .graveyard(P0, &[Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Card::Island, 2),
            ]),
    ];
}
