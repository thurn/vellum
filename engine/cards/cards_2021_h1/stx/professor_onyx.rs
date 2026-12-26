// Generated from the card store by `just card header`: notes go below the end marker.
//! Professor Onyx {4}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 5
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, each opponent loses 2 life
//! and you gain 2 life.
//! +1: You lose 1 life. Look at the top three cards of your library. Put one of them into your hand
//! and the rest into your graveyard.
//! −3: Each opponent sacrifices a creature with the greatest power among creatures that player
//! controls.
//! −8: Each opponent may discard a card. If they don't, they lose 3 life. Repeat this process six
//! more times.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const STRONGEST: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::GreatestOfController(Stat::Power, Types::CREATURE),
]);

static TORMENT_STEP: Effect = for_each_player(
    each_opponent(),
    &unless(
        &lose_life(Players::ThatPlayer, 3),
        Players::ThatPlayer,
        Cost::part(&CostPart::discard(Filter::Any)),
    ),
);

pub static CARD: CardDef = Printed::ProfessorOnyx
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })
            .magecraft()
            .effect(&sequence(&[
                lose_life(each_opponent(), 2),
                gain_life(you(), 2),
            ])),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            lose_life(you(), 1),
            dig_choose(
                you(),
                3,
                &Choose {
                    count: 1,
                    up_to: false,
                    filter: Filter::Any,
                    to: PutTo::Hand { reveal: false },
                    different: None,
                },
                LibraryRest::Graveyard,
            ),
        ])),
        Ability::activated(Cost::loyalty(-3)).effect(&sacrifice_chosen(
            each_opponent(),
            STRONGEST,
            1,
        )),
        Ability::activated(Cost::loyalty(-8)).effect(&do_times(&Amount::Fixed(7), &TORMENT_STEP)),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1).says_you_at(&[0]).joined(&[Join::Stop]),
    ])
    .card();
