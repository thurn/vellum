// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleshformer {2}{B}
//! Creature — Human Wizard, 2/2
//!
//! {W}{U}{B}{R}{G}: This creature gets +2/+2 and gains fear until end of turn. Target creature gets
//! -2/-2 until end of turn. Activate only during your turn. (A creature with fear can't be blocked
//! except by artifact creatures and/or black creatures.)
// End of the generated card header.
// Phase draft 8d984a1b7727: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fleshformer
    .abilities(&[Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}")))
        .during_your_turn()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FEAR),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
