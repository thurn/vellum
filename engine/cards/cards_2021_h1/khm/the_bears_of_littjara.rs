// Generated from the card store by `just card header`: notes go below the end marker.
//! The Bears of Littjara {1}{G}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 2/2 blue Shapeshifter creature token with changeling.
//! II — Any number of target Shapeshifter creatures you control have base power and toughness 4/4.
//! III — Choose up to one target creature or planeswalker. Each creature with power 4 or greater
//! you control deals damage equal to its power to that permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

const BIG: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Whose(&Players::You),
    Filter::stat(Stat::Power, Comparison::AtLeast, StatValue::Number(4)),
]));

pub static CARD: CardDef = Printed::TheBearsOfLittjara
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &SHAPESHIFTER, 1)),
        Ability::chapter(2)
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Shapeshifter),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(4),
                    &Amount::Fixed(4),
                )],
                Duration::Indefinite,
            )),
        Ability::chapter(3)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&damage_from(
                BIG,
                &Recipients::Permanents(target()),
                Amount::Power(BIG),
            )),
    ])
    .card()
    .creating(&[&SHAPESHIFTER]);
