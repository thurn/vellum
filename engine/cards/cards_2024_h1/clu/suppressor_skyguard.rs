// Generated from the card store by `just card header`: notes go below the end marker.
//! Suppressor Skyguard {2}{W}{U}
//! Creature — Human Knight, 2/4
//!
//! Flying
//! Whenever a player attacks you, if that player has another opponent who isn't being attacked,
//! prevent all combat damage that would be dealt to you this combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::phrases::THAT_PLAYER_HAS_AN_UNATTACKED_OPPONENT;

const A_PLAYER_ATTACKS_YOU: Trigger =
    Trigger::attack_with(Players::EachPlayer, Filter::Any, Declared::ANY.at_you());

pub static CARD: CardDef = Printed::SuppressorSkyguard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&A_PLAYER_ATTACKS_YOU)
        .only_if(&THAT_PLAYER_HAS_AN_UNATTACKED_OPPONENT)
        .effect(&prevent_combat_damage_to_you_this_combat())])
    .card();
