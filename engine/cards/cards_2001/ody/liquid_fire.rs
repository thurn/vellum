// Generated from the card store by `just card header`: notes go below the end marker.
//! Liquid Fire {4}{R}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, choose a number between 0 and 5.
//! Liquid Fire deals X damage to target creature and 5 minus X damage to that creature's
//! controller, where X is the chosen number.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN_NUMBER: RuleChange = RuleChange::spell_x_at_most(&Amount::Fixed(5));

pub static CARD: CardDef = Printed::LiquidFire
    .abilities(&[
        Ability::rule_change(&CHOSEN_NUMBER).on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::Permanents(target()), Amount::X),
                    (
                        Recipients::Players(controller_of(target())),
                        Amount::Difference(&Amount::Fixed(5), &Amount::X),
                    ),
                ],
            })),
    ])
    .card();
