// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Short {2}{U}
//! Instant
//!
//! Tap all lands target player controls and that player loses all unspent mana.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaShort
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Tap(permanents_controlled_by(
                &target_player(),
                Filter::Types(Types::LAND),
            )),
            Effect::Keyword(&lose_unspent_mana(target_player())),
        ]))])
    .card();
