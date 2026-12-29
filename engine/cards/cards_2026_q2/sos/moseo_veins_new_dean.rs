// Generated from the card store by `just card header`: notes go below the end marker.
//! Moseo, Vein's New Dean {2}{B}
//! Legendary Creature — Bird Skeleton Warlock, 2/1
//!
//! Flying
//! When Moseo enters, create a 1/1 black and green Pest creature token with "Whenever this token
//! attacks, you gain 1 life."
//! Infusion — At the beginning of your end step, if you gained life this turn, return up to one
//! target creature card with mana value X or less from your graveyard to the battlefield, where X
//! is the amount of life you gained this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Moseo, Vein's New Dean
static PEST: CardDef = Token::PestToken
    .abilities(&[whenever_attacks(&gain_life(you(), 1))])
    .card();

const LIFE_GAINED: Amount = Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn);

pub static CARD: CardDef = Printed::MoseoVeinsNewDean
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &PEST, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                LIFE_GAINED,
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    creature(),
                    yours(),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::Amount(&LIFE_GAINED),
                    ),
                ]),
            ))
            .effect(&return_to_battlefield(target()))
            .where_x(),
    ])
    .flavor_words(&[FlavorWord::new(1, "Infusion")])
    .card()
    .creating(&[&PEST]);
