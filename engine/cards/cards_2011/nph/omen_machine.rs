// Generated from the card store by `just card header`: notes go below the end marker.
//! Omen Machine {6}
//! Artifact
//!
//! Players can't draw cards.
//! At the beginning of each player's draw step, that player exiles the top card of their library.
//! If it's a land card, the player puts it onto the battlefield. Otherwise, the player casts it
//! without paying its mana cost if able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_PLAYER: Players = that_player();

pub static CARD: CardDef = Printed::OmenMachine
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::CANT_DRAW_CARDS),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::EachPlayer)).effect(&sequence(
            &[
                exile(top_of_library(&THAT_PLAYER, 1)),
                if_else(
                    Condition::Is(those(), land()),
                    &put_onto_battlefield(&onto_battlefield_under(those(), THAT_PLAYER)),
                    &cast_free_if_able(THAT_PLAYER, those()),
                ),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
