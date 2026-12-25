// Generated from the card store by `just card header`: notes go below the end marker.
//! Denethor, Ruling Steward {1}{W}{B}
//! Legendary Creature — Human Noble, 2/4
//!
//! At the beginning of your end step, if a creature died under your control this turn, create a 1/1
//! white Human Soldier creature token.
//! {2}, Sacrifice another creature: Each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 5099ad456d60, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Denethor, Ruling Steward
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::DenethorRulingSteward
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
