// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Guildmage {W/U}{W/U}
//! Creature — Vedalken Wizard, 2/2
//!
//! {2}{W}: Tap target creature.
//! {2}{U}: Counter target activated ability. (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::one(TargetKind::ActivatedAbility, Filter::Any))
            .effect(&counter(target())),
    ])
    .card();
