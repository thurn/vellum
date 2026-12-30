// Generated from the card store by `just card header`: notes go below the end marker.
//! Scroll Rack {2}
//! Artifact
//!
//! {1}, {T}: Exile any number of cards from your hand face down. Put that many cards from the top
//! of your library into your hand. Then look at the exiled cards and put them on top of your
//! library in any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED: Amount = Amount::Count(&Objects::ExiledThisWay);

pub static CARD: CardDef = Printed::ScrollRack
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .any_number()
                    .places(Place::Exile, Place::None),
            ),
            Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
                those(),
            ))),
            Effect::ReturnToHand(Objects::LibraryTop {
                players: &Players::You,
                count: &EXILED,
            }),
            look_at(you(), Objects::ExiledThisWay),
            put_into_library(Objects::ExiledThisWay, LibraryPosition::TopAnyOrder),
        ])),
    ])
    .card();
