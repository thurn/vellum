// Generated from the card store by `just card header`: notes go below the end marker.
//! Impetuous Protege {2}{R}
//! Creature — Human Warrior, 0/4
//!
//! Partner with Proud Mentor (When this creature enters, target player may put Proud Mentor into
//! their hand from their library, then shuffle.)
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest power
//! among tapped creatures your opponents control.
// End of the generated card header.
// Provisional (unread 7182a899c006, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpetuousProtege
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Proud Mentor")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Proud Mentor"))),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Greatest(
                        Stat::Power,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                            Filter::Tapped,
                        ])),
                    ),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
