// Generated from the card store by `just card header`: notes go below the end marker.
//! Glademuse {2}{G}
//! Creature — Beast, 2/4
//!
//! Whenever a player casts a spell, if it's not their turn, that player draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glademuse
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::ThatPlayer)))
            .effect(&draw(that_player(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
