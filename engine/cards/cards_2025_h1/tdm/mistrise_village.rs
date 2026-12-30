// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistrise Village
//! Land
//!
//! This land enters tapped unless you control a Mountain or a Forest.
//! {T}: Add {U}.
//! {U}, {T}: The next spell you cast this turn can't be countered.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistriseVillage
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Mountain),
                Filter::Subtype(Subtype::Forest),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP])).effect(&Effect::Keyword(
            &KeywordEffect::NextSpell(NextSpellEffect::NextSpellCantBeCountered(you())),
        )),
    ])
    .card();
