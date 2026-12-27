// Generated from the card store by `just card header`: notes go below the end marker.
//! Feudkiller's Verdict {4}{W}{W}
//! Kindred Sorcery — Giant
//!
//! You gain 10 life. Then if you have more life than an opponent, create a 5/5 white Giant Warrior
//! creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Feudkiller's Verdict
static GIANT_WARRIOR: CardDef = Token::GiantWarriorTokenW.card();

pub static CARD: CardDef = Printed::FeudkillersVerdict
    .abilities(&[Ability::spell().effect(&sequence(&[
        gain_life(you(), 10),
        if_then(
            Condition::Compare(
                Amount::Life(Players::You),
                Comparison::MoreThan,
                Amount::Fewest(Players::EachOpponent, &Amount::Life(Players::You)),
            ),
            &create_tokens(you(), &GIANT_WARRIOR, 1),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&GIANT_WARRIOR]);
