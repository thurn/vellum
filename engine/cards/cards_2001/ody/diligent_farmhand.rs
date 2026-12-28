// Generated from the card store by `just card header`: notes go below the end marker.
//! Diligent Farmhand {G}
//! Creature — Human Druid, 1/1
//!
//! {1}{G}, Sacrifice this creature: Search your library for a basic land card, put that card onto
//! the battlefield tapped, then shuffle.
//! If this card is in a graveyard, effects from spells named Muscle Burst count it as a card named
//! Muscle Burst.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Muscle Burst counts this card in a graveyard as one of its own.
static AS_MUSCLE_BURST: RuleChange = RuleChange::counted_as_named("Muscle Burst");

pub static CARD: CardDef = Printed::DiligentFarmhand
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::SACRIFICE])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::rule_change(&AS_MUSCLE_BURST).in_graveyard(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAND: &str = Card::DiligentFarmhand;
    const BURST: &str = Card::MuscleBurst;

    pub const SCENARIOS: &[Scenario] = &[
        // +3/+3, and +1/+1 for the Farmhand in the graveyard. The one it pumps doesn't count.
        Scenario::new("Muscle Burst counts a Diligent Farmhand in a graveyard")
            .interaction(&[BURST])
            .battlefield(P0, &[HAND, Card::Forest, Card::Forest])
            .hand(P0, &[BURST])
            .graveyard(P1, &[HAND])
            .actions(&[ME.casts(BURST), Resolve, ME.pt(HAND, 5, 5)]),
    ];
}
