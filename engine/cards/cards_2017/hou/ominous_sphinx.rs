// Generated from the card store by `just card header`: notes go below the end marker.
//! Ominous Sphinx {3}{U}{U}
//! Creature — Sphinx, 4/4
//!
//! Flying
//! Whenever you cycle or discard a card, target creature an opponent controls gets -2/-0 until end
//! of turn.
// End of the generated card header.
// Provisional (unread 5071d01e87df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OminousSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::discards(Players::You))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
