// Generated from the card store by `just card header`: notes go below the end marker.
//! Baron Vladimir Harkonnen {3}{U}{B}{R}
//! Legendary Creature — Human Noble, 3/5
//!
//! Whenever an opponent sacrifices a nontoken creature, you draw a card.
//! {T}, Sacrifice another legendary creature: Target opponent sacrifices a nontoken creature of
//! their choice and loses 3 life.
// End of the generated card header.

use crate::prelude::*;

const NONTOKEN_CREATURE_OF_AN_OPPONENT: Trigger = Trigger::sacrifices(
    Players::EachOpponent,
    vellum_card::Subject::A(Filter::All(&[creature(), nontoken()])),
);

pub static CARD: CardDef = Printed::BaronVladimirHarkonnen
    .abilities(&[
        Ability::triggered(&NONTOKEN_CREATURE_OF_AN_OPPONENT).effect(&draw(you(), 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::All(&[
                creature(),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])),
        ]))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), Filter::All(&[creature(), nontoken()]), 1),
            lose_life(target_player(), 3),
        ])),
    ])
    .wordings(&[
        Wording::of(0).says_you(),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();
