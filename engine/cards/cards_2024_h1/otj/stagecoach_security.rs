// Generated from the card store by `just card header`: notes go below the end marker.
//! Stagecoach Security {4}{W}
//! Creature — Human Soldier, 4/5
//!
//! When this creature enters, creatures you control get +1/+1 and gain vigilance until end of turn.
//! Plot {3}{W} (You may pay {3}{W} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Phase draft d9b386ce9dc3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StagecoachSecurity
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::plot(mana("{3}{W}")),
    ])
    .card();
