// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror-Mad Phantasm {3}{U}{U}
//! Creature — Spirit, 5/1
//!
//! Flying
//! {1}{U}: This creature's owner shuffles it into their library. If that player does, they reveal
//! cards from the top of that library until a card named Mirror-Mad Phantasm is revealed. The
//! player puts that card onto the battlefield and all other cards revealed this way into their
//! graveyard.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorMadPhantasm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}"))).effect(&sequence(&[
            shuffle_into(owner_of(this()), this()),
            if_then(
                Condition::Did,
                &reveal_until_then(
                    owner_of(those()),
                    Filter::Named(Card::MirrorMadPhantasm),
                    &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Graveyard),
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Mirror-Mad Phantasm shuffles into an empty library and returns to the battlefield",
    )
    .battlefield(P0, &[Card::MirrorMadPhantasm, Card::Island, Card::Island])
    .library(P0, &[])
    .actions(&[
        ME.activates(Card::MirrorMadPhantasm, 0),
        Resolve,
        ME.controls(Card::MirrorMadPhantasm, 1),
        ME.has_cards(Zone::Library, 0),
        ME.has_cards(Zone::Graveyard, 0),
    ])];
}
