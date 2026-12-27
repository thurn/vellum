// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfhunter's Quiver {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{T}: This creature deals 1 damage to any target" and "{T}: This creature
//! deals 3 damage to target Werewolf creature."
//! Equip {5}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolfhuntersQuiver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        }),
        Ability::equip(mana("{5}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::Name)])])
    .grants(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Werewolf),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
