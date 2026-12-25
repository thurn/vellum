// Generated from the card store by `just card header`: notes go below the end marker.
//! Lokhust Heavy Destroyer {1}{B}{B}{B}
//! Artifact Creature — Necron, 3/2
//!
//! Flying
//! Enmitic Exterminator — When this creature enters, each player sacrifices a creature of their
//! choice.
//! Unearth {5}{B}{B}{B} ({5}{B}{B}{B}: Return this card from your graveyard to the battlefield. It
//! gains haste. Exile it at the beginning of the next end step or if it would leave the
//! battlefield. Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (unread 49f5de5d7ec9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LokhustHeavyDestroyer
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::CREATURE),
            1,
        )),
        Ability::unearth(mana("{5}{B}{B}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Enmitic Exterminator")])
    .card();
