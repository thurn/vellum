// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter's Talent {1}{G}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, target creature you control deals damage equal to its power to target
//! creature you don't control.
//! {1}{G}: Level 2
//! Whenever you attack, target attacking creature gets +1/+0 and gains trample until end of turn.
//! {3}{G}: Level 3
//! At the beginning of your end step, if you control a creature with power 4 or greater, draw a
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntersTalent
    .abilities(&[
        when_enters(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: target(),
            to: &Recipients::Permanents(nth_target(1)),
            amount: Amount::Power(target()),
        }))
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Whose(&Players::You)),
            ])),
        ]),
        Ability::level(2, Cost::mana(mana("{1}{G}"))),
        Ability::triggered(&Trigger::attack(Players::You))
            .at_class_level(2)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
            ])))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::level(3, Cost::mana(mana("{3}{G}"))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .at_class_level(3)
            .only_if(&exists(&permanents(Filter::All(&[
                creature(),
                yours(),
                power_at_least(4),
            ]))))
            .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
