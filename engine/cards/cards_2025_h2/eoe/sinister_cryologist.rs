// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Cryologist {2}{U}
//! Creature — Jellyfish Wizard, 2/3
//!
//! When this creature enters, target creature an opponent controls gets -3/-0 until end of turn.
//! Warp {U} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Phase draft 7341382469d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinisterCryologist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, 0)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Warp(mana("{U}"))])
    .card();
