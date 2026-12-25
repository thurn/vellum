// Generated from the card store by `just card header`: notes go below the end marker.
//! Rok-Tahk, Budding Scientist {4}{G}{G}
//! Legendary Creature — Brikar Scientist, 5/5
//!
//! Creatures you control have "{T}: Add {G}{G}."
//! When Rok-Tahk enters, create Murf, a legendary 0/1 green Ooze Slug creature token with
//! indestructible.
// End of the generated card header.
// Provisional (unread 30975ea2d2a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rok-Tahk, Budding Scientist
static MURF: CardDef = Token::Murf.keywords(Keywords::INDESTRUCTIBLE).card();

pub static CARD: CardDef = Printed::RokTahkBuddingScientist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        when_enters(&create_tokens(you(), &MURF, 1)),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2))])
    .card()
    .creating(&[&MURF]);
