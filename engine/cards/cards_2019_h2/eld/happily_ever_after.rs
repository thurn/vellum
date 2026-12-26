// Generated from the card store by `just card header`: notes go below the end marker.
//! Happily Ever After {2}{W}
//! Enchantment
//!
//! When this enchantment enters, each player gains 5 life and draws a card.
//! At the beginning of your upkeep, if there are five colors among permanents you control, there
//! are six or more card types among permanents you control and/or cards in your graveyard, and your
//! life total is greater than or equal to your starting life total, you win the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_PERMANENTS: Objects = permanents(yours());

pub static CARD: CardDef = Printed::HappilyEverAfter
    .abilities(&[
        when_enters(&sequence(&[
            gain_life(each_player(), 5),
            draw(each_player(), 1),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::All(&[
                Condition::Compare(
                    Amount::Distinct(Quality::Color, &YOUR_PERMANENTS),
                    Comparison::Equal,
                    Amount::Fixed(5),
                ),
                Condition::Compare(
                    Amount::Distinct(
                        Quality::CardType,
                        &Objects::And(&YOUR_PERMANENTS, &graveyard_of(&you())),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(6),
                ),
                Condition::Compare(
                    Amount::Life(you()),
                    Comparison::AtLeast,
                    Amount::StartingLife(you()),
                ),
            ]))
            .effect(&win_game(you())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    // The Queen supplies all five colors. Only the Food token supplies artifact.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Food supplies the sixth card type")
        .at(1, P0, TurnStep::PostcombatMain)
        .interaction(&[Card::SliverQueen, Card::GildedGoose])
        .battlefield(
            P0,
            &[Card::HappilyEverAfter, Card::SliverQueen, Card::Forest],
        )
        .graveyard(P0, &[Prop::Instant, Prop::Sorcery])
        .hand(P0, &[Card::GildedGoose])
        .library(P1, &[Card::Plains; 3])
        .actions(&[
            ME.casts(Card::GildedGoose),
            Resolve,
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            wins(ME),
        ])];
}
