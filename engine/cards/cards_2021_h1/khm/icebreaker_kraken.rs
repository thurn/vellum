// Generated from the card store by `just card header`: notes go below the end marker.
//! Icebreaker Kraken {10}{U}{U}
//! Snow Creature — Kraken, 8/8
//!
//! Affinity for snow lands (This spell costs {1} less to cast for each snow land you control.)
//! When this creature enters, artifacts and creatures target opponent controls don't untap during
//! that player's next untap step.
//! Return three snow lands you control to their owner's hand: Return this creature to its owner's
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SNOW_LAND: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::SNOW),
    Filter::Types(Types::LAND),
]);

pub static CARD: CardDef = Printed::IcebreakerKraken
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[SNOW_LAND, yours()])),
        ))),
        when_enters(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::KeepTapped(target_player(), Types::ARTIFACT.union(Types::CREATURE)),
        )))
        .target(&TargetSpec::opponent()),
        Ability::activated(Cost::part(&CostPart::Chosen(
            CostAction::ReturnToHand,
            Chosen {
                zone: Zone::Battlefield,
                filter: SNOW_LAND,
                other: false,
                measure: Measure::Count(3),
            },
        )))
        .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Icebreaker Kraken keeps artifacts and creatures tapped, including later ones",
    )
    .interaction(&[
        Card::MarbleChalice,
        Card::ReassemblingSkeleton,
        Card::SilvercoatLion,
    ])
    .battlefield(
        P0,
        &[
            Card::SilvercoatLion,
            Card::MarbleChalice,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .graveyard(P0, &[Card::ReassemblingSkeleton])
    .battlefield(P1, &[Card::Island; 12])
    .hand(P1, &[Card::IcebreakerKraken])
    .library(P0, &[Card::Island; 6])
    .library(P1, &[Card::Island; 6])
    .actions(&[
        ME.activates(Card::MarbleChalice, 0),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(Card::SilvercoatLion),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(Card::IcebreakerKraken),
        Resolve,
        Resolve,
        THEM.passes(),
        ME.activates(Card::ReassemblingSkeleton, 0),
        advance_to(3, TurnStep::PostcombatMain),
        ME.tapped(Card::SilvercoatLion, 1),
        ME.tapped(Card::MarbleChalice, 1),
        ME.tapped(Card::ReassemblingSkeleton, 1),
    ])];
}
