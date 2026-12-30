// Generated from the card store by `just card header`: notes go below the end marker.
//! Archway of Innovation
//! Land
//!
//! This land enters tapped unless you control an Island.
//! {T}: Add {U}.
//! {U}, {T}: The next spell you cast this turn has improvise. (Your artifacts can help cast that
//! spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchwayOfInnovation
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Island),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP])).effect(&Effect::Keyword(
            &KeywordEffect::NextSpell(NextSpellEffect::NextSpellHas(you(), Keywords::IMPROVISE)),
        )),
    ])
    .card();
