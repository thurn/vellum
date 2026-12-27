// Generated from the card store by `just card header`: notes go below the end marker.
//! Sequestered Stash
//! Land
//!
//! {T}: Add {C}.
//! {4}, {T}, Sacrifice this land: Mill five cards. Then you may put an artifact card from your
//! graveyard on top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::SequesteredStash
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sequence(&[
                mill(you(), 5),
                Effect::ChooseCards {
                    player: you(),
                    among: cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::ARTIFACT),
                    ),
                    count: Amount::Fixed(1),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose),
                },
                put_into_library(those(), LibraryPosition::Top),
            ]),
        ),
    ])
    .card();
