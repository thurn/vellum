// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Gifts {1}{B}
//! Instant
//!
//! Until end of turn, target creature gets +2/+0 and gains "When this creature dies, return it to
//! the battlefield under its owner's control."
// End of the generated card header.
// Provisional (unread 7a7b0b287d86, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicGifts
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(2, 0), Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&return_to_battlefield(Objects::TriggeredOnIn(
            Zone::Graveyard,
        ))),
    ])
    .card();
