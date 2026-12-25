// Generated from the card store by `just card header`: notes go below the end marker.
//! Geistblast {2}{R}
//! Instant
//!
//! Geistblast deals 2 damage to any target.
//! {2}{U}, Exile this card from your graveyard: Copy target instant or sorcery spell you control.
//! You may choose new targets for the copy.
// End of the generated card header.
// Provisional (unread ad72794bd45e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Geistblast
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::of(
            mana("{2}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
        ))
        .effect(&copy_spell(target())),
    ])
    .card();
