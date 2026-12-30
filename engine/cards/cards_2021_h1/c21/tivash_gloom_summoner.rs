// Generated from the card store by `just card header`: notes go below the end marker.
//! Tivash, Gloom Summoner {4}{B}
//! Legendary Creature — Human Warlock, 4/4
//!
//! Lifelink
//! At the beginning of your end step, if you gained life this turn, you may pay X life, where X is
//! the amount of life you gained this turn. If you do, create an X/X black Demon creature token
//! with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

static DEMON: CardDef = Token::DemonToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_DEMON: SizedTokens = SizedTokens {
    player: you(),
    token: &DEMON,
    count: Amount::Fixed(1),
    size: Amount::Carried,
};
const LIFE_GAINED: Amount = Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn);

pub static CARD: CardDef = Printed::TivashGloomSummoner
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&you_gained_life_at_least(1))
            .where_x()
            .effect(&with_saved_count(
                &LIFE_GAINED,
                &sequence(&[
                    may_pay_cost(
                        you(),
                        Cost::of_parts(&[CostPart::LifeFor(&Amount::Carried)]),
                    ),
                    if_then(if_you_do(), &Effect::CreateSizedTokens(&SIZED_DEMON)),
                ]),
            )),
    ])
    .card()
    .creating(&[&DEMON]);
