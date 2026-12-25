// Generated from the card store by `just card header`: notes go below the end marker.
//! Insatiable Avarice {B}
//! Sorcery
//!
//! Spree (Choose one or more additional costs.)
//! + {2} — Search your library for a card, then shuffle and put that card on top.
//! + {B}{B} — Target player draws three cards and loses 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InsatiableAvarice
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(&search(you(), Filter::Any, Found::OnTopAfterShuffle), &[])
            .costed(mana("{2}"), None),
        Mode::new(
            &sequence(&[draw(target_player(), 3), lose_life(target_player(), 3)]),
            &[TargetSpec::player()],
        )
        .costed(mana("{B}{B}"), None),
    ]))])
    .card();
