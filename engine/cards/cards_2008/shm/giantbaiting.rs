// Generated from the card store by `just card header`: notes go below the end marker.
//! Giantbaiting {2}{R/G}
//! Sorcery
//!
//! Create a 4/4 red and green Giant Warrior creature token with haste. Exile it at the beginning of
//! the next end step.
//! Conspire (As you cast this spell, you may tap two untapped creatures you control that share a
//! color with it. When you do, copy it.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Giantbaiting
static GIANT_WARRIOR: CardDef = Token::GiantWarriorTokenRg.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::Giantbaiting
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &GIANT_WARRIOR, 1),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Conspire])
    .card()
    .creating(&[&GIANT_WARRIOR]);
