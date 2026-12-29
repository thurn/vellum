// Generated from the card store by `just card header`: notes go below the end marker.
//! Valentina Allegra de Fontaine {2}{B}
//! Legendary Creature — Human Spy Villain, 2/3
//!
//! Other Villains you control are Heroes in addition to their other types.
//! {T}: Target Hero you control connives. Activate only as a sorcery. (Draw a card, then discard a
//! card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ValentinaAllegraDeFontaine
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Villain),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Hero)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Hero),
                Filter::Whose(&Players::You),
            ])))
            .effect(&Effect::Keyword(&KeywordEffect::Connive {
                objects: target(),
                count: Amount::Fixed(1),
            })),
    ])
    .card();
