// Generated from the card store by `just card header`: notes go below the end marker.
//! Jiang Yanggu {4}{G}
//! Legendary Planeswalker — Yanggu, loyalty 4
//!
//! +1: Target creature gets +2/+2 until end of turn.
//! −1: If you don't control a creature named Mowu, create Mowu, a legendary 3/3 green Dog creature
//! token.
//! −5: Until end of turn, target creature gains trample and gets +X/+X, where X is the number of
//! lands you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MOWU: CardDef = Token::Mowu.card();

const A_MOWU: Objects = permanents(Filter::All(&[creature(), Filter::Named("Mowu"), yours()]));

const YOUR_LANDS: Objects = permanents(Filter::All(&[Filter::Types(Types::LAND), yours()]));

pub static CARD: CardDef = Printed::JiangYanggu
    .abilities(&[
        Ability::loyalty(1)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::loyalty(-1).effect(&if_then(
            Condition::Not(&exists(&A_MOWU)),
            &create_tokens(you(), &MOWU, 1),
        )),
        Ability::loyalty(-5)
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::plus_pt_by(
                        &Amount::Count(&YOUR_LANDS),
                        &Amount::Count(&YOUR_LANDS),
                    ),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card()
    .creating(&[&MOWU]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YANGGU: &str = Card::JiangYanggu;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Jiang Yanggu's −1 makes nothing while you control Mowu")
            .battlefield(P0, &[YANGGU])
            .permanents(P0, &[Permanent::token("Mowu")])
            .actions(&[
                ME.activates(YANGGU, 1),
                Resolve,
                ME.has(Zone::Battlefield, "Mowu", 1),
                ME.has_loyalty(YANGGU, 3),
            ]),
        Scenario::new("Jiang Yanggu's −5 counts lands once as it resolves")
            .permanents(
                P0,
                &[Permanent::new(YANGGU).counters(CounterKind::Loyalty, 5)],
            )
            .battlefield(P0, &[Prop::GreenCreature, Card::Forest, Card::Forest])
            .hand(P0, &[Card::Forest])
            .actions(&[
                ME.activates(YANGGU, 2),
                Resolve,
                ME.pt(Prop::GreenCreature, 4, 4),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 3),
                ME.pt(Prop::GreenCreature, 4, 4),
                ME.done_attacking(),
            ]),
    ];
}
