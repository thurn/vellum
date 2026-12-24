// Generated from the card store by `just card header`: notes go below the end marker.
//! Skorpekh Lord {2}{B}
//! Artifact Creature — Necron Noble, 3/2
//!
//! Menace
//! Command Protocols — Other artifact creatures you control get +1/+0 and have menace.
//! Unearth {2}{B} ({2}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread eedbc04f4139, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkorpekhLord
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::unearth(mana("{2}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Command Protocols")])
    .card();
