// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloud, Ex-SOLDIER {2}{R}{G}{W}
//! Legendary Creature — Human Soldier Mercenary, 4/4
//!
//! Haste
//! When Cloud enters, attach up to one target Equipment you control to it.
//! Whenever Cloud attacks, draw a card for each equipped attacking creature you control. Then if
//! Cloud has power 7 or greater, create two Treasure tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CloudExSoldier
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&attach(target(), this())),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::Attacking,
                    Filter::Equipped,
                ]))),
            },
            Effect::If {
                condition: Condition::Compare(
                    Amount::Power(this()),
                    Comparison::AtLeast,
                    Amount::Fixed(7),
                ),
                then: &create_tokens(you(), &TREASURE, 2),
                otherwise: None,
            },
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card()
    .creating(&[&TREASURE]);

