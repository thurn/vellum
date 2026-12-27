// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo Mage {1}{U}{U}
//! Creature — Human Wizard, 2/3
//!
//! Level up {1}{U} ({1}{U}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 2-3
//! 2/4
//! {U}{U}, {T}: Copy target instant or sorcery spell. You may choose new targets for the copy.
//! LEVEL 4+
//! 2/5
//! {U}{U}, {T}: Copy target instant or sorcery spell twice. You may choose new targets for the
//! copies.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoMage
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{1}{U}"))),
        Ability::static_ability(&LayerSpec::leveled::<2, 3>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(4)),
            Modification::grant(0),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<4>(&[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(5)),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
            .effect(&copy_spell(target())),
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
            .effect(&copy_spell_times(target(), Amount::Fixed(2))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
