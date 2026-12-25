// Generated from the card store by `just card header`: notes go below the end marker.
//! Cavalier of Night {2}{B}{B}{B}
//! Creature — Elemental Knight, 4/5
//!
//! Lifelink
//! When this creature enters, you may sacrifice another creature. When you do, destroy target
//! creature an opponent controls.
//! When this creature dies, return target creature card with mana value 3 or less from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 83d77576e5ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CavalierOfNight
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
