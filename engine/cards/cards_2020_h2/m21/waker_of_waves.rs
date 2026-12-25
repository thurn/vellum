// Generated from the card store by `just card header`: notes go below the end marker.
//! Waker of Waves {5}{U}{U}
//! Creature — Whale, 7/7
//!
//! Creatures your opponents control get -1/-0.
//! {1}{U}, Discard this card: Look at the top two cards of your library. Put one of them into your
//! hand and the other into your graveyard.
// End of the generated card header.
// Provisional (unread 2ed4ef073a3c, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakerOfWaves
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, 0)],
        }),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::DISCARD]))
            .in_hand()
            .effect(&dig_choose(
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
            )),
    ])
    .card();
