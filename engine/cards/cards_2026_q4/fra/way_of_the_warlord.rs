// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Warlord {2}{R}
//! Legendary Enchantment
//!
//! When Way of the Warlord enters, empower Jace 5. (Put five loyalty counters on a Jace token you
//! control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Planeswalkers you control have "[−4]: This planeswalker deals 2 damage to up to one target
//! creature or planeswalker and 2 damage to target player."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WayOfTheWarlord
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(5))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::loyalty(-4))
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ),
            TargetSpec::player(),
        ])
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::Permanents(target()), Amount::Fixed(2)),
                (Recipients::Players(nth_target_player(1)), Amount::Fixed(2)),
            ],
        }))])
    .card()
    .creating(&[&JACE_TOKEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
