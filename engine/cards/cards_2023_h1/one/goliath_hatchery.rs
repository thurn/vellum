// Generated from the card store by `just card header`: notes go below the end marker.
//! Goliath Hatchery {4}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, create two 3/3 green Phyrexian Beast creature tokens with toxic 1.
//! (Players dealt combat damage by them also get a poison counter.)
//! Corrupted — At the beginning of your upkeep, if an opponent has three or more poison counters,
//! choose a creature you control, then draw cards equal to its total toxic value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Goliath Hatchery
static PHYREXIAN_BEAST: CardDef = Token::PhyrexianBeastToken
    .abilities(&[Ability::toxic(1)])
    .card();

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::GoliathHatchery
    .abilities(&[
        when_enters(&create_tokens(you(), &PHYREXIAN_BEAST, 2)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&CORRUPTED)
            .effect(&sequence(&[
                choose(
                    you(),
                    permanents(creature_you_control()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                Effect::Draw {
                    player: you(),
                    count: Amount::TotalToxic(those()),
                },
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card()
    .creating(&[&PHYREXIAN_BEAST]);
