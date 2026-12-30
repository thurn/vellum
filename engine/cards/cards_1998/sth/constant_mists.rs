// Generated from the card store by `just card header`: notes go below the end marker.
//! Constant Mists {1}{G}
//! Instant
//!
//! Buyback—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast
//! this spell. If you do, put this card into your hand as it resolves.)
//! Prevent all combat damage that would be dealt this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConstantMists
    .casting(&[CastingOption::BuybackParts {
        cost: ManaCost::NONE,
        parts: &[CostPart::sacrifice(Filter::Types(Types::LAND))],
    }])
    .abilities(&[Ability::spell().effect(&prevent_damage(
        Recipients::Both(
            Players::EachPlayer,
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Any,
            },
        ),
        Prevention::All,
        None,
        PreventSide::To,
        true,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::ConstantMists;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Constant Mists bought back sacrifices a land and returns to hand")
                .battlefield(P0, &[Card::Forest, Card::Forest, Card::Mountain])
                .hand(P0, &[CARD_NAME])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: CARD_NAME,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    ME.picks(Card::Mountain),
                    Resolve,
                    ME.has(Zone::Hand, CARD_NAME, 1),
                    ME.has(Zone::Graveyard, Card::Mountain, 1),
                ]),
        ];
}
