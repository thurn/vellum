// Generated from the card store by `just card header`: notes go below the end marker.
//! Alistair, the Brigadier {1}{G}{W}{U}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Whenever you cast a historic spell, create a 1/1 white Soldier creature token. (Artifacts,
//! legendaries, and Sagas are historic.)
//! Whenever Alistair attacks, you may pay {8}. If you do, creatures you control get +X/+X until end
//! of turn, where X is the number of historic permanents you control.
// End of the generated card header.
// Provisional (unread 7e65814a9044, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Alistair, the Brigadier
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef =
    Printed::AlistairTheBrigadier
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
                .effect(&create_tokens(you(), &SOLDIER, 1)),
            Ability::triggered(&Trigger::ATTACKS)
                .where_x()
                .effect(&sequence(&[
                    may_pay(you(), mana("{8}")),
                    if_then(
                        if_you_do(),
                        &modify(
                            permanents(Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ])),
                            &[Modification::plus_pt_by(
                                &Amount::Count(&permanents(Filter::All(&[
                                    Filter::Whose(&Players::You),
                                    Filter::Historic,
                                ]))),
                                &Amount::Count(&permanents(Filter::All(&[
                                    Filter::Whose(&Players::You),
                                    Filter::Historic,
                                ]))),
                            )],
                            Duration::EndOfTurn,
                        ),
                    ),
                ])),
        ])
        .card()
        .creating(&[&SOLDIER]);
