// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin of the Hulk {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 1/1 green and white Citizen creature token.
//! II — Put two +1/+1 counters on target creature you control.
//! III — Target creature you control gets +3/+3 and gains trample until end of turn.
// End of the generated card header.
// Provisional (unread b99caa88b0b1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Origin of the Hulk
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::OriginOfTheHulk
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &CITIZEN, 1)),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::chapter(3)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&CITIZEN]);
