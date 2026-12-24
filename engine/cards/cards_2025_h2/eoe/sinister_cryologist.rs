// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Cryologist {2}{U}
//! Creature — Jellyfish Wizard, 2/3
//!
//! When this creature enters, target creature an opponent controls gets -3/-0 until end of turn.
//! Warp {U} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (unread 726567391b96, rulings, ui): `just set debt` says what is left to settle.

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
    .casting(&[CastingOption::warp(mana("{U}"))])
    .card();
