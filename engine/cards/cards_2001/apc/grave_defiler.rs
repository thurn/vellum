// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Defiler {3}{B}
//! Creature — Zombie, 2/1
//!
//! When this creature enters, reveal the top four cards of your library. Put all Zombie cards
//! revealed this way into your hand and the rest on the bottom of your library in any order.
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread f1638a69ad79, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraveDefiler
    .abilities(&[
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::Subtype(Subtype::Zombie),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        }),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
    ])
    .card();
