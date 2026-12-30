// Generated from the card store by `just card header`: notes go below the end marker.
//! Preferred Selection {2}{G}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, look at the top two cards of your library. You may sacrifice
//! this enchantment and pay {2}{G}{G}. If you do, put one of those cards into your hand. If you
//! don't, put one of those cards on the bottom of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP_TWO: Objects = top_of_library(&Players::You, 2);
/// Those of the two looked at that paying for it left in the library.
const STILL_THERE: Objects = matching(&Objects::Those, Filter::InZone(Zone::Library));

pub static CARD: CardDef = Printed::PreferredSelection
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            look_at(you(), TOP_TWO),
            may_pay_cost(
                you(),
                Cost::of(
                    mana("{2}{G}{G}"),
                    &[CostPart::This(CostAction::Sacrifice)],
                ),
            ),
            if_else(
                Condition::Did,
                &sequence(&[
                    choose(you(), STILL_THERE, Prompt::new(Purpose::Choose).most(1)),
                    return_to_hand(those()),
                ]),
                &sequence(&[
                    choose(you(), STILL_THERE, Prompt::new(Purpose::Choose).most(1)),
                    put_into_library(those(), LibraryPosition::Bottom),
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
