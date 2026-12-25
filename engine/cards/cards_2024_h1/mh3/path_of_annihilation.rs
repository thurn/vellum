// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of Annihilation {3}{G}
//! Enchantment
//!
//! Devoid (This card has no color.)
//! When this enchantment enters, create two 0/1 colorless Eldrazi Spawn creature tokens with
//! "Sacrifice this token: Add {C}."
//! Eldrazi you control have "{T}: Add one mana of any color."
//! Whenever you cast a creature spell with mana value 7 or greater, you gain 4 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

const HUGE: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[creature(), mana_value_at_least(7)]),
);

pub static CARD: CardDef = Printed::PathOfAnnihilation
    .keywords(Keywords::DEVOID)
    .abilities(&[
        when_enters(&create_tokens(you(), &ELDRAZI_SPAWN, 2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[yours(), Filter::Subtype(Subtype::Eldrazi)])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&HUGE).effect(&gain_life(you(), 4)),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card()
    .creating(&[&ELDRAZI_SPAWN]);
