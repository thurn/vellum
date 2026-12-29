// Generated from the card store by `just card header`: notes go below the end marker.
//! Aminatou, Veil Piercer {1}{W}{U}{B}
//! Legendary Creature — Human Wizard, 2/4
//!
//! At the beginning of your upkeep, surveil 2. (Look at the top two cards of your library, then put
//! any number of them into your graveyard and the rest on top of your library in any order.)
//! Each enchantment card in your hand has miracle. Its miracle cost is equal to its mana cost
//! reduced by {4}. (You may cast a card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENCHANTMENTS_IN_HAND: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[
        yours(),
        Filter::InZone(Zone::Hand),
        Filter::Types(Types::ENCHANTMENT),
    ])),
    condition: None,
    modifications: &[Modification::GrantMiracleReduced(4)],
};

pub static CARD: CardDef = Printed::AminatouVeilPiercer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 2)),
        Ability::static_ability(&ENCHANTMENTS_IN_HAND),
    ])
    .card();
