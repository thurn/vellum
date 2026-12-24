// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodrite Invoker {2}{B}
//! Creature — Vampire Shaman, 3/1
//!
//! {8}: Target player loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (unread 1e418e9126bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodriteInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{8}")))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 3),
            gain_life(you(), 3),
        ]))])
    .card();
