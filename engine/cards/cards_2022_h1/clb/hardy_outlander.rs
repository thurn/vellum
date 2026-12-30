// Generated from the card store by `just card header`: notes go below the end marker.
//! Hardy Outlander {1}{G}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever this creature attacks a player, if no opponent has
//! more life than that player, another target creature you control gets +X/+X until end of turn,
//! where X is this creature's power."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SOURCE_POWER: Amount = Amount::Power(this());

pub static CARD: CardDef = Printed::HardyOutlander
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::ATTACKS.attacking(Players::EachOpponent))
            .only_if(&Condition::DefenderAtMaxOpponentLife)
            .target(&TargetSpec::permanent(creature_you_control()).other())
            .effect(&modify(
                target(),
                &[Modification::ModifyPtBy {
                    power: &SOURCE_POWER,
                    toughness: &SOURCE_POWER,
                    signs: PtSigns::Plus,
                }],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
