// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnglare Invoker {2}{W}
//! Creature — Kor Wizard, 2/1
//!
//! Flying
//! {8}: Tap all creatures target player controls.
// End of the generated card header.
// Provisional (unread 47ffdd19440b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnglareInvoker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{8}")))
        .target(&TargetSpec::player())
        .effect(&Effect::Tap(permanents_controlled_by(
            &target_player(),
            Filter::Types(Types::CREATURE),
        )))])
    .card();
