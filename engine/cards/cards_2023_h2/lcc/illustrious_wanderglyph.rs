// Generated from the card store by `just card header`: notes go below the end marker.
//! Illustrious Wanderglyph {4}{W}
//! Artifact Creature — Golem, 2/2
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! Other artifact creatures you control get +2/+2 as long as you have the city's blessing.
//! At the beginning of each upkeep, create a 1/1 colorless Gnome artifact creature token.
// End of the generated card header.
// Provisional (unread 9eebfbe6b310, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Illustrious Wanderglyph
static GNOME: CardDef = Token::GnomeToken.card();

pub static CARD: CardDef = Printed::IllustriousWanderglyph
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            condition: Some(Condition::Holds(
                Players::You,
                PlayerDesignation::CitysBlessing,
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &GNOME, 1)),
    ])
    .card()
    .creating(&[&GNOME]);
