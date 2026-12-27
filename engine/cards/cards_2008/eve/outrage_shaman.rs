// Generated from the card store by `just card header`: notes go below the end marker.
//! Outrage Shaman {3}{R}{R}
//! Creature — Goblin Shaman, 2/2
//!
//! Chroma — When this creature enters, it deals damage to target creature equal to the number of
//! red mana symbols in the mana costs of permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of red mana symbols in the mana costs of permanents you control".
const SYMBOLS: Amount = Amount::ManaSymbols {
    objects: permanents(yours()),
    colors: Colors::RED,
};

pub static CARD: CardDef = Printed::OutrageShaman
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: SYMBOLS,
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Chroma")])
    .card();
