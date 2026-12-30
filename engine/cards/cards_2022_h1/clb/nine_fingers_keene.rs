// Generated from the card store by `just card header`: notes go below the end marker.
//! Nine-Fingers Keene {1}{B}{G}{U}
//! Legendary Creature — Human Rogue, 4/4
//!
//! Menace
//! Ward—Pay 9 life.
//! Whenever Nine-Fingers Keene deals combat damage to a player, look at the top nine cards of your
//! library. You may put a Gate card from among them onto the battlefield. Then if you control nine
//! or more Gates, put the rest into your hand. Otherwise, put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.

use crate::prelude::*;

const NINE: Objects = top_of_library(&Players::You, 9);

const GATE: Filter = Filter::Subtype(Subtype::Gate);

pub static CARD: CardDef = Printed::NineFingersKeene
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(9)])),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            look_at(you(), NINE),
            may_choose(
                you(),
                matching(&NINE, GATE),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
            if_else(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[GATE, yours()]))),
                    Comparison::AtLeast,
                    Amount::Fixed(9),
                ),
                &return_to_hand(Objects::LookedAt),
                &put_into_library(Objects::LookedAt, LibraryPosition::BottomRandom),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
