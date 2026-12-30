// Generated from the card store by `just card header`: notes go below the end marker.
//! Haunting Imitation {2}{U}
//! Sorcery
//!
//! Each player reveals the top card of their library. For each creature card revealed this way,
//! create a token that's a copy of that card, except it's 1/1, it's a Spirit in addition to its
//! other types, and it has flying. If no creature cards were revealed this way, return Haunting
//! Imitation to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "For each creature card revealed this way".
const REVEALED_CREATURES: Objects = matching(&Objects::Those, creature());

pub static CARD: CardDef = Printed::HauntingImitation
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::AddSubtype(Subtype::Spirit),
        CopyChange::AddKeywords(Keywords::FLYING),
    ])])
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal(top_of_library(&Players::EachPlayer, 1)),
        if_else(
            Condition::Is(REVEALED_CREATURES, creature()),
            &create_copy_except(you(), REVEALED_CREATURES, ExceptIx::new(0)),
            &return_to_hand(this()),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IMITATION: &str = Card::HauntingImitation;
    const BEAR: &str = Prop::Vanilla;
    const CAST: Scenario = Scenario::new("cast")
        .hand(P0, &[IMITATION])
        .battlefield(P0, &[Card::Island, Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        CAST.titled("Haunting Imitation copies each revealed creature card as a 1/1 flier")
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[BEAR, Card::Island])
            .actions(&[
                ME.casts(IMITATION),
                Resolve,
                ME.controls(BEAR, 1),
                THEM.has(Zone::Library, BEAR, 1),
                ME.has(Zone::Graveyard, IMITATION, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(19),
            ]),
        CAST.titled("Haunting Imitation returns to hand when no creature card is revealed")
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(IMITATION),
                Resolve,
                ME.has(Zone::Hand, IMITATION, 1),
            ]),
    ];
}
