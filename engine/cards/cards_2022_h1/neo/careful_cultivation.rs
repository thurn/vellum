// Generated from the card store by `just card header`: notes go below the end marker.
//! Careful Cultivation {2}{G}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! As long as enchanted permanent is a creature, it gets +1/+3 and has reach and "{T}: Add {G}{G}."
//! Channel — {1}{G}, Discard this card: Create a 1/1 green Human Monk creature token with "{T}: Add
//! {G}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Careful Cultivation
static HUMAN_MONK: CardDef = Token::HumanMonkToken
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

pub static CARD: CardDef = Printed::CarefulCultivation
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Types(Types::CREATURE),
            )),
            modifications: &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::REACH),
                Modification::grant(0),
            ],
        }),
        Ability::channel(mana("{1}{G}")).effect(&create_tokens(you(), &HUMAN_MONK, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2))])
    .card()
    .creating(&[&HUMAN_MONK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
