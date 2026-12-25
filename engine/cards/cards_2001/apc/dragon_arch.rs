// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Arch {5}
//! Artifact
//!
//! {2}, {T}: You may put a multicolored creature card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (unread 13b7a98ada43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonArch
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Multicolored]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();
