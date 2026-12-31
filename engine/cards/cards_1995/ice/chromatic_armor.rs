// Generated from the card store by `just card header`: notes go below the end marker.
//! Chromatic Armor {1}{W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! As this Aura enters, choose a color.
//! This Aura enters with a sleight counter on it.
//! Prevent all damage that would be dealt to enchanted creature by sources of the last chosen
//! color.
//! {X}: Put a sleight counter on this Aura and choose a color. X is the number of sleight counters
//! on this Aura.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromaticArmor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Sleight,
            &Amount::Fixed(1),
        )),
        Ability::replacing(&Replacement::prevents_damage_matching(&DamageMatch {
            source: Filter::Chosen(ChosenKind::Color),
            to: Some(Recipients::Permanents(Objects::AttachedTo)),
            combat: None,
        })),
        Ability::activated(Cost::part(&CostPart::GenericMana(&Amount::Counters(
            Objects::This,
            CounterKind::Sleight,
        ))))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Sleight, 1),
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Color,
                among: None,
            },
            Effect::LinkChosen,
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
