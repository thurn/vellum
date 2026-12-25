// Generated from the card store by `just card header`: notes go below the end marker.
//! Adéwalé, Breaker of Chains {1}{U}{B}
//! Legendary Creature — Human Assassin Pirate, 4/1
//!
//! When Adéwalé enters, reveal the top six cards of your library. Put an Assassin, Pirate, or
//! Vehicle card from among them into your hand and the rest on the bottom of your library in a
//! random order.
//! Whenever a Vehicle you control deals combat damage to a player, you may return this card from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static TAKE: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::AnyOf(&[
        Filter::Subtype(Subtype::Assassin),
        Filter::Subtype(Subtype::Pirate),
        Filter::Subtype(Subtype::Vehicle),
    ]),
    to: PutTo::Hand { reveal: false },
    different: None,
};

pub static CARD: CardDef = Printed::AdewaleBreakerOfChains
    .abilities(&[
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(6),
            take: Taken::ChooseRevealed(&TAKE),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[Filter::Subtype(Subtype::Vehicle), yours()])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .in_graveyard()
        .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
