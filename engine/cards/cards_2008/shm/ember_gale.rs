// Generated from the card store by `just card header`: notes go below the end marker.
//! Ember Gale {3}{R}
//! Sorcery
//!
//! Creatures target player controls can't block this turn. Ember Gale deals 1 damage to each white
//! and/or blue creature that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberGale
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: target_player(),
                    what: Governed::Block(permanents(creature_you_control())),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            Effect::DealDamage {
                to: Recipients::Permanents(permanents_controlled_by(
                    &target_player(),
                    Filter::All(&[
                        creature(),
                        Filter::AnyOf(&[
                            Filter::Colors(Colors::WHITE),
                            Filter::Colors(Colors::BLUE),
                        ]),
                    ]),
                )),
                amount: Amount::Fixed(1),
            },
        ]))])
    .card();
