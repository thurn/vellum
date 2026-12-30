// Generated from the card store by `just card header`: notes go below the end marker.
//! Mordor on the March {3}{B}{R}
//! Sorcery
//!
//! Exile a creature card from your graveyard. Create a token that's a copy of it. It gains haste
//! until end of turn. Exile it at the beginning of the next end step.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MordorOnTheMarch
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            create_copy(you(), those()),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            delay_with(2, those()),
        ])),
        Ability::storm(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
