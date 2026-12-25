// Generated from the card store by `just card header`: notes go below the end marker.
//! Y'shtola, Night's Blessed {1}{W}{U}{B}
//! Legendary Creature — Cat Warlock, 2/4
//!
//! Vigilance
//! At the beginning of each end step, if a player lost 4 or more life this turn, you draw a card.
//! Whenever you cast a noncreature spell with mana value 3 or greater, Y'shtola deals 2 damage to
//! each opponent and you gain 2 life.
// End of the generated card header.
// Provisional (unread 995f9fe58282, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[noncreature(), mana_value_at_least(3)]) },
);

pub static CARD: CardDef = Printed::YshtolaNightsBlessed
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachPlayer,
                    &Amount::Tally(Players::You, Tally::LifeLost, Span::ThisTurn),
                ),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .says_you()
            .effect(&draw(you(), 1)),
        Ability::triggered(&TRIGGER_0)
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(2),
                },
                gain_life(you(), 2),
            ])),
    ])
    .card();
