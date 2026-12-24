// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Guildmage {U/R}{U/R}
//! Creature — Human Wizard, 2/2
//!
//! ({U/R} can be paid with either {U} or {R}.)
//! {2}{U}: Copy target instant spell you control with mana value 2 or less. You may choose new
//! targets for the copy.
//! {2}{R}: Copy target sorcery spell you control with mana value 2 or less. You may choose new
//! targets for the copy.
// End of the generated card header.
// Provisional (unread 6db9224a0a5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IzzetGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[
                    Filter::Types(Types::INSTANT),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(2),
                ]),
            ))
            .effect(&copy_spell(target())),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[
                    Filter::Types(Types::SORCERY),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(2),
                ]),
            ))
            .effect(&copy_spell(target())),
    ])
    .card();
