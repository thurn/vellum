// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear, Fire, Foes! {X}{R}
//! Sorcery
//!
//! Damage can't be prevented this turn. Fear, Fire, Foes! deals X damage to target creature and 1
//! damage to each other creature with the same controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ITS_CONTROLLER: Players = Players::ControllerOf(target());

static NO_PREVENTION: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::PreventDamage { combat_only: false },
    when: When::Never,
};

pub static CARD: CardDef = Printed::FearFireFoes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(&NO_PREVENTION, Duration::EndOfTurn),
            Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::Permanents(target()), Amount::X),
                    (
                        Recipients::Permanents(permanents_controlled_by(
                            &ITS_CONTROLLER,
                            Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Not(&Filter::OneOf(&target())),
                            ]),
                        )),
                        Amount::Fixed(1),
                    ),
                ],
            }),
        ]))])
    .card();
