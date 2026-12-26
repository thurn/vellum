// Generated from the card store by `just card header`: notes go below the end marker.
//! Firja's Retribution {1}{W}{W}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 4/4 white Angel Warrior creature token with flying and vigilance.
//! II — Until end of turn, Angels you control gain "{T}: Destroy target creature with power less
//! than this creature's power."
//! III — Angels you control gain double strike until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Firja's Retribution
static ANGEL_WARRIOR: CardDef = Token::AngelWarriorToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::FirjasRetribution
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &ANGEL_WARRIOR, 1)),
        Ability::chapter(2).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Angel),
            ])),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
        Ability::chapter(3).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Angel),
            ])),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
            ]),
        ))
        .effect(&destroy(target()))])
    .card()
    .creating(&[&ANGEL_WARRIOR]);
