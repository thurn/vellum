// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacyn, Guardian Angel {2}{W}{W}{W}
//! Legendary Creature — Angel, 5/4
//!
//! Flying, vigilance
//! {1}{W}: Prevent all damage that would be dealt to another target creature this turn by sources
//! of the color of your choice.
//! {5}{W}{W}: Prevent all damage that would be dealt to target player or planeswalker this turn by
//! sources of the color of your choice.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use vellum_card::SpecIx;

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvacynGuardianAngel
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::creature().other())
            .effect(&prevent_all_damage_from(
                &Filter::Chosen(ChosenKind::Color),
                Recipients::Permanents(target()),
            )),
        Ability::activated(Cost::mana(mana("{5}{W}{W}")))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&prevent_all_damage_from(
                &Filter::Chosen(ChosenKind::Color),
                Recipients::target(SpecIx::new(0)),
            )),
    ])
    .card();
