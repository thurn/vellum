// Generated from the card store by `just card header`: notes go below the end marker.
//! Mythos of Snapdax {2}{W}{W}
//! Sorcery
//!
//! Each player chooses an artifact, a creature, an enchantment, and a planeswalker from among the
//! nonland permanents they control, then sacrifices the rest. If {B}{R} was spent to cast this
//! spell, you choose the permanents for each player instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An artifact, a creature, an enchantment, and a planeswalker".
const KEPT: &[Types] = &[
    Types::ARTIFACT,
    Types::CREATURE,
    Types::ENCHANTMENT,
    Types::PLANESWALKER,
];

pub static CARD: CardDef = Printed::MythosOfSnapdax
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::SpentMana(mana("{B}{R}")),
        &keep_by_type_chosen_by_you_sacrifice_rest(Players::EachPlayer, nonland(), KEPT),
        &keep_by_type_sacrifice_rest(Players::EachPlayer, nonland(), KEPT),
    ))])
    .card();
