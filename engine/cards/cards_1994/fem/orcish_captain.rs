// Generated from the card store by `just card header`: notes go below the end marker.
//! Orcish Captain {R}
//! Creature — Orc Warrior, 1/1
//!
//! {1}: Flip a coin. If you win the flip, target Orc creature gets +2/+0 until end of turn. If you
//! lose the flip, it gets -0/-2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrcishCaptain
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Orc),
            ]),
        ))
        .effect(&sequence(&[
            flip_coin(you()),
            if_else(
                if_you_win_the_flip(),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(0, -2)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
