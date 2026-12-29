// Generated from the card store by `just card header`: notes go below the end marker.
//! Rodolf Duskbringer {5}{B}
//! Legendary Creature — Vampire Angel, 4/4
//!
//! Flying, deathtouch, lifelink
//! Whenever you gain life, Rodolf Duskbringer gains indestructible until end of turn.
//! At the beginning of your end step, you may pay {1}{W/B}. When you do, return target creature
//! card with mana value X or less from your graveyard to the battlefield, where X is the amount of
//! life you gained this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RodolfDuskbringer
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{W/B}")),
                reflexive(Condition::Did, 2),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Tally(
                        Players::You,
                        Tally::LifeGained,
                        Span::ThisTurn,
                    )),
                ),
            ])))
            .effect(&return_to_battlefield(target()))
            .where_x(),
    ])
    .card();
