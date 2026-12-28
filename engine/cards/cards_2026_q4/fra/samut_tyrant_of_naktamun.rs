// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut, Tyrant of Naktamun {1}{U}
//! Legendary Creature — Human Wizard, 2/1
//!
//! Instant and sorcery spells you control have split second. (As long as a spell with split second
//! is on the stack, players can't cast spells or activate abilities that aren't mana abilities.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamutTyrantOfNaktamun
    .abilities(
        &[Ability::rule_change(&RuleChange::spells_have_split_second(
            instant_or_sorcery(),
        ))],
    )
    .card();
