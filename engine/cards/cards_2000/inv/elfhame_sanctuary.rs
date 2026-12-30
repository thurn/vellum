// Generated from the card store by `just card header`: notes go below the end marker.
//! Elfhame Sanctuary {1}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may search your library for a basic land card, reveal that
//! card, put it into your hand, then shuffle. If you do, you skip your draw step this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_DRAW_STEP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TakeStep(TurnStep::Draw),
    when: When::Never,
};

pub static CARD: CardDef = Printed::ElfhameSanctuary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &sequence(&[
                search(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    Found::RevealToHand,
                ),
                change_rule(&NO_DRAW_STEP, Duration::EndOfTurn),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
