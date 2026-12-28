// Generated from the card store by `just card header`: notes go below the end marker.
//! Acorn Harvest {3}{G}
//! Sorcery
//!
//! Create two 1/1 green Squirrel creature tokens.
//! Flashback—{1}{G}, Pay 3 life. (You may cast this card from your graveyard for its flashback
//! cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Acorn Harvest
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::AcornHarvest
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SQUIRREL, 2))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{G}"),
        parts: &[CostPart::Life(3)],
    }])
    .card()
    .creating(&[&SQUIRREL]);
