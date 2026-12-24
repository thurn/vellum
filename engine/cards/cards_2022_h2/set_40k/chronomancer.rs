// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronomancer {1}{B}
//! Artifact Creature — Necron Wizard, 1/1
//!
//! Flying
//! Atomic Transmutation — {1}, {T}, Sacrifice another artifact: Draw a card.
//! Unearth {2}{B} ({2}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft cd1aaab17646: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chronomancer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .effect(&draw(you(), 1)),
        Ability::unearth(mana("{2}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Atomic Transmutation")])
    .card();
