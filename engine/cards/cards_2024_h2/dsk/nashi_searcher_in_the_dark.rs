// Generated from the card store by `just card header`: notes go below the end marker.
//! Nashi, Searcher in the Dark {U}{B}
//! Legendary Creature — Rat Ninja Wizard, 2/2
//!
//! Menace
//! Whenever Nashi deals combat damage to a player, you mill that many cards. You may put any number
//! of legendary and/or enchantment cards from among them into your hand. If you put no cards into
//! your hand this way, put a +1/+1 counter on Nashi.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_OR_ENCHANTMENT: Filter = Filter::AnyOf(&[
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Types(Types::ENCHANTMENT),
]);

static EFFECT: Effect = sequence(&[
    Effect::Mill {
        player: you(),
        count: Amount::Carried,
    },
    choose_any_number(
        you(),
        Objects::Matching(&those(), LEGENDARY_OR_ENCHANTMENT),
        Prompt::new(Purpose::Look).places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
    if_then(
        Condition::Not(&Condition::Did),
        &add_counters(this(), CounterKind::PlusOne, 1),
    ),
]);

pub static CARD: CardDef = Printed::NashiSearcherInTheDark
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&EFFECT)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
