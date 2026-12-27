// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterspout Weavers {3}{U}{U}
//! Creature — Merfolk Wizard, 3/3
//!
//! Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it
//! shares a creature type with this creature, you may reveal it. If you do, each creature you
//! control gains flying until end of turn.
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
            if_then(
                if_you_do(),
                &modify(
                    permanents(creature_you_control()),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
            ),
        ]),
    ),
]);
pub static CARD: CardDef = Printed::WaterspoutWeavers
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).effect(&KINSHIP)])
    .flavor_words(&[FlavorWord::new(0, "Kinship")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
