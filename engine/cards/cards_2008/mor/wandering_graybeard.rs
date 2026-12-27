// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Graybeard {3}{W}{W}
//! Creature — Giant Wizard, 4/4
//!
//! Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it
//! shares a creature type with this creature, you may reveal it. If you do, you gain 4 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KINSHIP: Effect = sequence(&[
    may(you(), &look_at(you(), top_of_library(&Players::You, 1))),
    if_then(
        Condition::Is(
            those(),
            Filter::SharesCreatureTypeWithObjects(&Objects::This),
        ),
        &sequence(&[
            may(you(), &reveal(those())),
            if_then(if_you_do(), &gain_life(you(), 4)),
        ]),
    ),
]);
pub static CARD: CardDef = Printed::WanderingGraybeard
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).effect(&KINSHIP)])
    .flavor_words(&[FlavorWord::new(0, "Kinship")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
