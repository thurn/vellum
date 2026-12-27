// Generated from the card store by `just card header`: notes go below the end marker.
//! Kithkin Zephyrnaut {2}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it
//! shares a creature type with this creature, you may reveal it. If you do, this creature gets
//! +2/+2 and gains flying and vigilance until end of turn.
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
                    this(),
                    &[
                        Modification::ModifyPt(2, 2),
                        Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
                    ],
                    Duration::EndOfTurn,
                ),
            ),
        ]),
    ),
]);
pub static CARD: CardDef = Printed::KithkinZephyrnaut
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).effect(&KINSHIP)])
    .flavor_words(&[FlavorWord::new(0, "Kinship")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
