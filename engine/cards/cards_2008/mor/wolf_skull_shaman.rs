// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolf-Skull Shaman {1}{G}
//! Creature — Elf Shaman, 2/2
//!
//! Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it
//! shares a creature type with this creature, you may reveal it. If you do, create a 2/2 green Wolf
//! creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WOLF: CardDef = Token::WolfToken.card();

static KINSHIP: Effect = sequence(&[
    may(you(), &look_at(you(), top_of_library(&Players::You, 1))),
    if_then(
        Condition::Is(
            those(),
            Filter::SharesCreatureTypeWithObjects(&Objects::This),
        ),
        &sequence(&[
            may(you(), &reveal(those())),
            if_then(if_you_do(), &create_tokens(you(), &WOLF, 1)),
        ]),
    ),
]);
pub static CARD: CardDef = Printed::WolfSkullShaman
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).effect(&KINSHIP)])
    .flavor_words(&[FlavorWord::new(0, "Kinship")])
    .card()
    .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
