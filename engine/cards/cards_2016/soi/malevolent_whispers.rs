// Generated from the card store by `just card header`: notes go below the end marker.
//! Malevolent Whispers {3}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gets +2/+0 and gains
//! haste until end of turn.
//! Madness {3}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 9ebad00420d0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalevolentWhispers
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{3}{R}"))])
    .card();
