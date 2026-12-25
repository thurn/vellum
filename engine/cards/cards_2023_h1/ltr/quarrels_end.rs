// Generated from the card store by `just card header`: notes go below the end marker.
//! Quarrel's End {2}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, discard a card.
//! Draw two cards and create a 1/1 white Human Soldier creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Quarrel's End
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::QuarrelsEnd
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        create_tokens(you(), &HUMAN_SOLDIER, 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
