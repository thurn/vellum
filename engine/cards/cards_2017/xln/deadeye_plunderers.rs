// Generated from the card store by `just card header`: notes go below the end marker.
//! Deadeye Plunderers {3}{U}{B}
//! Creature — Human Pirate, 3/3
//!
//! This creature gets +1/+1 for each artifact you control.
//! {2}{U}{B}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one
//! mana of any color.")
// End of the generated card header.
// Phase draft 9112b76541e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::DeadeyePlunderers
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::mana(mana("{2}{U}{B}"))).effect(&create_tokens(
            you(),
            &TREASURE,
            1,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);
