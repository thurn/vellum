// Generated from the card store by `just card header`: notes go below the end marker.
//! Dropkick Bomber {2}{R}
//! Creature — Goblin Warrior, 2/3
//!
//! Other Goblins you control get +1/+1.
//! {R}: Until end of turn, another target Goblin you control gains flying and "When this creature
//! deals combat damage, sacrifice it."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DropkickBomber
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Goblin),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Goblin),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE).effect(&sacrifice(this()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
