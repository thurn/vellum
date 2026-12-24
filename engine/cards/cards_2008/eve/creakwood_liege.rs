// Generated from the card store by `just card header`: notes go below the end marker.
//! Creakwood Liege {1}{B/G}{B/G}{B/G}
//! Creature — Horror, 2/2
//!
//! Other black creatures you control get +1/+1.
//! Other green creatures you control get +1/+1.
//! At the beginning of your upkeep, you may create a 1/1 black and green Worm creature token.
// End of the generated card header.
// Phase draft 42b4c2cb8c51: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Creakwood Liege
static WORM: CardDef = Token::WormToken.card();

pub static CARD: CardDef = Printed::CreakwoodLiege
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::BLACK),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &create_tokens(you(), &WORM, 1))),
    ])
    .card()
    .creating(&[&WORM]);
