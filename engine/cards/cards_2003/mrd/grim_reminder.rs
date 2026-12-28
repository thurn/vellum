// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Reminder {2}{B}
//! Instant
//!
//! Search your library for a nonland card and reveal it. Each opponent who cast a spell this turn
//! with the same name as that card loses 6 life. Then shuffle.
//! {B}{B}: Return this card from your graveyard to your hand. Activate only during your upkeep.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimReminder
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            search(you(), Filter::Not(&land()), Found::KeepWithoutShuffle),
            reveal(those()),
            lose_life(
                Players::Who(
                    &Players::EachOpponent,
                    &Condition::PlayerCastSameNameThisTurn(Players::You, &Objects::Those),
                ),
                6,
            ),
            shuffle(you()),
        ])),
        Ability::activated(Cost::mana(mana("{B}{B}")))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REMINDER: &str = Card::GrimReminder;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the opponent who cast a spell with the revealed card's name loses 6 life")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[Card::Forest; 2])
            .hand(P1, &[BEARS])
            .hand(P0, &[REMINDER])
            .library(P0, &[BEARS])
            .actions(&[
                THEM.casts(BEARS),
                ME.casts(REMINDER),
                Resolve,
                ME.picks_up_to(BEARS),
                THEM.life(14),
                ME.life(20),
            ]),
        Scenario::new("a card with another name than the spells cast costs no life")
            .interaction(&[Card::HillGiant])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[Card::Forest; 2])
            .hand(P1, &[BEARS])
            .hand(P0, &[REMINDER])
            .library(P0, &[Card::HillGiant])
            .actions(&[
                THEM.casts(BEARS),
                ME.casts(REMINDER),
                Resolve,
                ME.picks_up_to(Card::HillGiant),
                THEM.life(20),
            ]),
    ];
}
