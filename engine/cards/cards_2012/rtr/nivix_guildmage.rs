// Generated from the card store by `just card header`: notes go below the end marker.
//! Nivix Guildmage {U}{R}
//! Creature — Human Wizard, 2/2
//!
//! {1}{U}{R}: Draw a card, then discard a card.
//! {2}{U}{R}: Copy target instant or sorcery spell you control. You may choose new targets for the
//! copy.
// End of the generated card header.
// Provisional (unread 26f5c33405d0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NivixGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}{R}")))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::mana(mana("{2}{U}{R}")))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
            ))
            .effect(&copy_spell(target())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
