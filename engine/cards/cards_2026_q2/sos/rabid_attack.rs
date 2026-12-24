// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabid Attack {1}{B}
//! Instant
//!
//! Until end of turn, any number of target creatures you control each get +1/+0 and gain "When this
//! creature dies, draw a card."
// End of the generated card header.
// Provisional (unread 2536e63192b5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RabidAttack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0), Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
