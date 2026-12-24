// Generated from the card store by `just card header`: notes go below the end marker.
//! Long River Lurker {2}{U}
//! Creature — Frog Scout, 2/3
//!
//! Ward {1}
//! Other Frogs you control have ward {1}.
//! When this creature enters, target creature you control can't be blocked this turn. Whenever that
//! creature deals combat damage this turn, you may exile it. If you do, return it to the
//! battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const OTHER_FROGS: Filter = Filter::All(&[Filter::Subtype(Subtype::Frog), yours()]);

pub static CARD: CardDef = Printed::LongRiverLurker
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(OTHER_FROGS)),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                delay_with(3, target()),
            ])),
        // "Whenever that creature deals combat damage this turn": the creature is the one the
        // enters ability carries.
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::Anything,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&sequence(&[
            may(you(), &exile(carried_object())),
            if_then(if_you_do(), &return_to_battlefield(those())),
        ])),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
