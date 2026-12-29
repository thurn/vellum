// Generated from the card store by `just card header`: notes go below the end marker.
//! Star Athlete {1}{R}{R}
//! Creature — Human Warrior, 3/2
//!
//! Menace
//! Whenever this creature attacks, choose up to one target nonland permanent. Its controller may
//! sacrifice it. If they don't, this creature deals 5 damage to that player.
//! Blitz {3}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarAthlete
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, nonland()))
            .effect(&sequence(&[
                may(controller_of(target()), &sacrifice(target())),
                if_then(
                    Condition::Not(&Condition::Did),
                    &Effect::DealDamage {
                        to: Recipients::Players(controller_of(target())),
                        amount: Amount::Fixed(5),
                    },
                ),
            ])),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .casting(&[CastingOption::Blitz {
        cost: mana("{3}{R}"),
        parts: &[],
    }])
    .card();
