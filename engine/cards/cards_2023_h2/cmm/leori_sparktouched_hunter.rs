// Generated from the card store by `just card header`: notes go below the end marker.
//! Leori, Sparktouched Hunter {U}{R}{W}
//! Legendary Creature — Elemental Cat, 3/3
//!
//! Flying, vigilance
//! Whenever Leori deals combat damage to a player, choose a planeswalker type. Until end of turn,
//! whenever you activate an ability of a planeswalker of that type, copy that ability. You may
//! choose new targets for the copies.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Until end of turn, whenever you activate an ability of a planeswalker of that type".
static ACTIVATES_OF_THAT_TYPE: Trigger =
    Trigger::activates_ability_of(Players::You, Filter::Types(Types::PLANESWALKER))
        .until(Duration::EndOfTurn)
        .of_the_chosen_type();

pub static CARD: CardDef = Printed::LeoriSparktouchedHunter
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose_value(you(), ChosenKind::PlaneswalkerType),
            grant_trigger(1),
        ])),
        Ability::triggered(&ACTIVATES_OF_THAT_TYPE).effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
