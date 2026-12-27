// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellstutter Sprite {1}{U}
//! Creature — Faerie Wizard, 1/1
//!
//! Flash
//! Flying
//! When this creature enters, counter target spell with mana value X or less, where X is the number
//! of Faeries you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_FAERIES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Faerie),
    Filter::Whose(&Players::You),
]));

const UP_TO_YOUR_FAERIES: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::AtMost,
    StatValue::Amount(&Amount::Count(&YOUR_FAERIES)),
);

pub static CARD: CardDef = Printed::SpellstutterSprite
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Spell, UP_TO_YOUR_FAERIES))
        .effect(&counter(target()))])
    .card();
