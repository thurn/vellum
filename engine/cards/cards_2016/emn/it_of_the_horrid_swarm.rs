// Generated from the card store by `just card header`: notes go below the end marker.
//! It of the Horrid Swarm {8}
//! Creature — Eldrazi Insect, 4/4
//!
//! Emerge {6}{G} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, create two 1/1 green Insect creature tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::ItOfTheHorridSwarm
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .effect(&create_tokens(you(), &INSECT, 2))])
    .casting(&[CastingOption::emerge(
        mana("{6}{G}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card()
    .creating(&[&INSECT]);
