// Generated from the card store by `just card header`: notes go below the end marker.
//! Loran of the Third Path {2}{W}
//! Legendary Creature — Human Artificer, 2/1
//!
//! Vigilance
//! When Loran enters, destroy up to one target artifact or enchantment.
//! {T}: You and target opponent each draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoranOfTheThirdPath
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[draw(you(), 1), draw(target_player(), 1)])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
