// Generated from the card store by `just card header`: notes go below the end marker.
//! Hire a Crew {2}{R}
//! Instant
//!
//! Create a 2/1 black Villain creature token with menace, then creatures you control get +1/+0
//! until end of turn. (A creature with menace can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 574c3ebbcc5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hire a Crew
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::HireACrew
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &VILLAIN, 1),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&VILLAIN]);
