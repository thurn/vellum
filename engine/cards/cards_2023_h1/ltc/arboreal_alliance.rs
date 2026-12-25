// Generated from the card store by `just card header`: notes go below the end marker.
//! Arboreal Alliance {X}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, create an X/X green Treefolk creature token.
//! Whenever you attack with one or more Elves, populate. (Create a token that's a copy of a
//! creature token you control.)
// End of the generated card header.
// Provisional (unread 5766e9be51d3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Arboreal Alliance
use vellum_card::SizedTokens;
static TREEFOLK: CardDef = Token::TreefolkToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_TREEFOLK: SizedTokens = SizedTokens {
    player: you(),
    token: &TREEFOLK,
    count: Amount::Fixed(1),
    size: Amount::X,
};

pub static CARD: CardDef = Printed::ArborealAlliance
    .abilities(&[
        when_enters(&Effect::CreateSizedTokens(&SIZED_TREEFOLK)),
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Elf),
                    Declared::at_least(1),
                )
            },
        )
        .effect(&populate()),
    ])
    .card()
    .creating(&[&TREEFOLK]);
