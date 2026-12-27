// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Collusion {3}{B}{B}
//! Sorcery
//!
//! Buyback—Discard two cards. (You may discard two cards in addition to any other costs as you cast
//! this spell. If you do, put this card into your hand as it resolves.)
//! Search your library for a card, put that card into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicCollusion
    .casting(&[CastingOption::BuybackParts {
        cost: ManaCost::NONE,
        parts: &[CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                filter: Filter::Any,
                other: false,
                measure: Measure::Count(2),
            },
        )],
    }])
    .abilities(&[Ability::spell().effect(&search(you(), Filter::Any, Found::ToHand))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COLLUSION: &str = Card::DemonicCollusion;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Demonic Collusion bought back discards two cards and returns to its owner's hand",
    )
    .battlefield(P0, &[Card::Swamp; 5])
    .hand(P0, &[COLLUSION, Prop::Vanilla, Prop::Flier])
    .library(P0, &[Prop::GreenCreature])
    .actions(&[
        Action::Cast {
            player: P0,
            card: COLLUSION,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        ME.picks(Prop::Vanilla),
        Resolve,
        ME.has(Zone::Hand, Prop::GreenCreature, 1),
        ME.has(Zone::Hand, COLLUSION, 1),
        ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ME.has(Zone::Graveyard, Prop::Flier, 1),
    ])];
}
