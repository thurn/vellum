// Generated from the card store by `just card header`: notes go below the end marker.
//! Muzzio, Visionary Architect {1}{U}{U}
//! Legendary Creature — Human Artificer, 1/3
//!
//! {3}{U}, {T}: Look at the top X cards of your library, where X is the greatest mana value among
//! artifacts you control. You may put an artifact card from among them onto the battlefield. Put
//! the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread 4288b895e418, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuzzioVisionaryArchitect
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP]))
            .where_x()
            .effect(&dig_looking(
                you(),
                Amount::Greatest(
                    Stat::ManaValue,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Taken::Choose(&Choose {
                    count: 1,
                    up_to: true,
                    filter: Filter::Types(Types::ARTIFACT),
                    to: PutTo::Battlefield { tapped: false },
                    different: None,
                }),
                LibraryRest::Bottom(LibraryOrder::Any),
            )),
    ])
    .card();
