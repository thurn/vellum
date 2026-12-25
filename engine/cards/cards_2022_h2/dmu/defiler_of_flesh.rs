// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiler of Flesh {2}{B}{B}
//! Creature — Phyrexian Horror, 4/4
//!
//! Menace
//! As an additional cost to cast black permanent spells, you may pay 2 life. Those spells cost {B}
//! less to cast if you paid life this way. This effect reduces only the amount of black mana you
//! pay.
//! Whenever you cast a black permanent spell, target creature you control gets +1/+1 and gains
//! menace until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLACK_PERMANENT: Filter = Filter::All(&[
    Filter::Colors(Colors::BLACK),
    Filter::Types(Types::PERMANENT),
]);

pub static CARD: CardDef = Printed::DefilerOfFlesh
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LifeForLess {
                spells: BLACK_PERMANENT,
                color: ManaColor::Black,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(Players::You, BLACK_PERMANENT))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::MENACE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
