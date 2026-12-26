// Generated from the card store by `just card header`: notes go below the end marker.
//! Verity Circle {2}{U}
//! Enchantment
//!
//! Whenever a creature an opponent controls becomes tapped, if it isn't being declared as an
//! attacker, you may draw a card.
//! {4}{U}: Tap target creature without flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPOSING_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef =
    Printed::VerityCircle
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::becomes_tapped_not_attacking(vellum_card::Subject::A(
                        OPPOSING_CREATURE,
                    ))
                },
            )
            .effect(&may(you(), &draw(you(), 1))),
            Ability::activated(Cost::mana(mana("{4}{U}")))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    ]),
                ))
                .effect(&Effect::Tap(target())),
        ])
        .card();
