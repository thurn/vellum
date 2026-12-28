// Generated from the card store by `just card header`: notes go below the end marker.
//! Pattern Buffer Preservation {1}{B}
//! Sorcery
//!
//! Look at the top two cards of your library. Put one of them into your hand and the other into
//! your graveyard.
//! Beam me up {1}{B} (You may cast this card from your graveyard for {1}{B} if you also return a
//! creature you control to its owner's hand. Then exile this spell.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatternBufferPreservation
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        2,
        &Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::Hand { reveal: false },
            different: None,
        },
        LibraryRest::Graveyard,
    ))])
    .casting(&[CastingOption::beam_me_up(mana("{1}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::PatternBufferPreservation;
    const BEAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("beamed up, one card goes to hand and the other to the graveyard")
                .battlefield(P0, &[Card::Swamp, Card::Swamp, BEAR])
                .graveyard(P0, &[SPELL])
                .library(P0, &[Card::Island, Card::Mountain, Card::Forest])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: SPELL,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    ME.has(Zone::Hand, BEAR, 1),
                    Resolve,
                    ME.picks(Card::Mountain),
                    ME.has(Zone::Hand, Card::Mountain, 1),
                    ME.has(Zone::Graveyard, Card::Island, 1),
                    ME.has(Zone::Exile, SPELL, 1),
                ]),
        ];
}
