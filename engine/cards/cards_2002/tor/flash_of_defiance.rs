// Generated from the card store by `just card header`: notes go below the end marker.
//! Flash of Defiance {1}{R}
//! Sorcery
//!
//! Green creatures and white creatures can't block this turn.
//! Flashback—{1}{R}, Pay 3 life. (You may cast this card from your graveyard for its flashback
//! cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlashOfDefiance
    .abilities(&[Ability::spell().effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Block(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN.union(Colors::WHITE)),
            ]))),
            when: When::Never,
        },
        Duration::EndOfTurn,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{R}"),
        parts: &[CostPart::Life(3)],
    }])
    .card();
