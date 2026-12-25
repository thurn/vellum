// Generated from the card store by `just card header`: notes go below the end marker.
//! Raffine's Silencer {2}{B}
//! Creature — Human Assassin, 1/1
//!
//! When this creature enters, it connives. (Draw a card, then discard a card. If you discarded a
//! nonland card, put a +1/+1 counter on this creature.)
//! When this creature dies, target creature an opponent controls gets -X/-X until end of turn,
//! where X is this creature's power.
// End of the generated card header.
// Provisional (unread 96cb0d317124, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RaffinesSilencer
    .abilities(&[
        when_enters(&connives(this())),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Power(Objects::This),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
