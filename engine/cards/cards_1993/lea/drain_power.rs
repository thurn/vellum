// Generated from the card store by `just card header`: notes go below the end marker.
//! Drain Power {U}{U}
//! Sorcery
//!
//! Target player activates a mana ability of each land they control. Then that player loses all
//! unspent mana and you add the mana lost this way.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrainPower
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Keyword(&activate_mana_ability_of_each(
                target_player(),
                Filter::Types(Types::LAND),
            )),
            Effect::Keyword(&take_unspent_mana(target_player())),
        ]))])
    .card();
