// Generated from the card store by `just card header`: notes go below the end marker.
//! Tallyman of Nurgle {2}{B}
//! Creature — Astartes Warrior, 2/3
//!
//! Lifelink
//! The Seven-fold Chant — At the beginning of your end step, if a creature died this turn, you draw
//! a card and you lose 1 life. If seven or more creatures died this turn, instead you draw seven
//! cards and you lose 7 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "[n] or more creatures died this turn", under any player's control.
const fn died_at_least(n: u8) -> Condition {
    Condition::Compare(
        Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(n),
    )
}

pub static CARD: CardDef = Printed::TallymanOfNurgle
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&const { died_at_least(1) })
            .effect(&if_else(
                died_at_least(7),
                &sequence(&[draw(you(), 7), lose_life(you(), 7)]),
                &sequence(&[draw(you(), 1), lose_life(you(), 1)]),
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "The Seven-fold Chant")])
    .card();
