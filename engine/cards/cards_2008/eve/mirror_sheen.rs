// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Sheen {1}{U/R}{U/R}
//! Enchantment
//!
//! {1}{U/R}{U/R}: Copy target instant or sorcery spell that targets you. You may choose new targets
//! for the copy.
// End of the generated card header.
// Provisional (unread 59effb09f032, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorSheen
    .abilities(&[Ability::activated(Cost::mana(mana("{U/R}{U/R}{1}")))
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[
                instant_or_sorcery(),
                Filter::Targets {
                    what: &Recipients::Players(Players::You),
                    only: false,
                },
            ]),
        ))
        .effect(&copy_spell(target()))])
    .card();
