// Generated from the card store by `just card header`: notes go below the end marker.
//! Tymna the Weaver {1}{W}{B}
//! Legendary Creature — Human Cleric, 2/2
//!
//! Lifelink
//! At the beginning of each of your postcombat main phases, you may pay X life, where X is the
//! number of opponents that were dealt combat damage this turn. If you do, draw X cards.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of opponents that were dealt combat damage this turn", counting opponents who have
/// left the game since.
const X: Amount = Amount::PlayersWho(
    Players::EachOpponent,
    &Condition::Compare(
        Amount::Tally(Players::You, Tally::CombatDamageTaken, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
);

pub static CARD: CardDef = Printed::TymnaTheWeaver
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You))
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of_parts(&[CostPart::LifeFor(&X)])),
                if_then(
                    if_you_do(),
                    &Effect::Draw {
                        player: you(),
                        count: X,
                    },
                ),
            ]))
            .where_x(),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
