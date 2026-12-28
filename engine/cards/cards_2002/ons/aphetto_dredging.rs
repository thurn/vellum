// Generated from the card store by `just card header`: notes go below the end marker.
//! Aphetto Dredging {3}{B}
//! Sorcery
//!
//! Return up to three target creature cards of the creature type of your choice from your graveyard
//! to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AphettoDredging
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Owned(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::The(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Aphetto Dredging returns the cards of the chosen creature type")
            .interaction(&[Card::RagingGoblin, Card::GoblinPiker, Card::LlanowarElves])
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[Card::AphettoDredging])
            .graveyard(
                P0,
                &[Card::RagingGoblin, Card::GoblinPiker, Card::LlanowarElves],
            )
            .actions(&[
                ME.casts(Card::AphettoDredging),
                ME.chooses_named("Goblin"),
                ME.target_count(2),
                ME.targets(Card::RagingGoblin),
                Resolve,
                ME.has(Zone::Hand, Card::RagingGoblin, 1),
                ME.has(Zone::Hand, Card::GoblinPiker, 1),
                ME.has(Zone::Graveyard, Card::LlanowarElves, 1),
            ]),
        // Terror of the Peaks prices spells by their targets. With no creature card to
        // choose, there is no type to price, and the spell is still cast with no target.
        Scenario::new("Aphetto Dredging is cast with no creature card while targets are priced")
            .interaction(&[Card::TerrorOfThePeaks])
            .battlefield(P0, &[Card::Swamp; 4])
            // The land to play keeps P0's priority open.
            .hand(P0, &[Card::AphettoDredging, Card::Swamp])
            .battlefield(P1, &[Card::TerrorOfThePeaks])
            .actions(&[
                ME.casts(Card::AphettoDredging),
                ME.chooses_named("Dragon"),
                Resolve,
                ME.has(Zone::Graveyard, Card::AphettoDredging, 1),
            ]),
    ];
}
