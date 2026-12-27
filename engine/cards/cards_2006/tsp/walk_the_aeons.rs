// Generated from the card store by `just card header`: notes go below the end marker.
//! Walk the Aeons {4}{U}{U}
//! Sorcery
//!
//! Buyback—Sacrifice three Islands. (You may sacrifice three Islands in addition to any other costs
//! as you cast this spell. If you do, put this card into your hand as it resolves.)
//! Target player takes an extra turn after this one.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkTheAeons
    .casting(&[CastingOption::BuybackParts {
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice_n(Filter::Subtype(Subtype::Island), 3)],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&extra_turn(target_player()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WALK: &str = Card::WalkTheAeons;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Walk the Aeons bought back sacrifices three Islands and returns to its owner's hand",
    )
    .battlefield(P0, &[Card::Island; 6])
    .hand(P0, &[WALK])
    .actions(&[
        Action::Cast {
            player: P0,
            card: WALK,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        ME.targets_player(ME),
        Resolve,
        ME.has(Zone::Hand, WALK, 1),
        ME.has(Zone::Graveyard, Card::Island, 3),
        ME.controls(Card::Island, 3),
    ])];
}
