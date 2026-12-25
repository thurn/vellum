// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska, Golgari Queen {2}{B}{G}
//! Legendary Planeswalker — Vraska, loyalty 4
//!
//! +2: You may sacrifice another permanent. If you do, you gain 1 life and draw a card.
//! −3: Destroy target nonland permanent with mana value 3 or less.
//! −9: You get an emblem with "Whenever a creature you control deals combat damage to a player,
//! that player loses the game."
// End of the generated card header.
// Provisional (unread ed63b853dc87, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};
pub static EMBLEM: CardDef = card(
    "Vraska, Golgari Queen Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&lose_game(that_player()))]),
    ],
);

pub static CARD: CardDef = Printed::VraskaGolgariQueen
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
            .effect(&sequence(&[
                may(you(), &sacrifice_another(you(), Filter::Any)),
                if_then(
                    Condition::Did,
                    &sequence(&[gain_life(you(), 1), draw(you(), 1)]),
                ),
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-9)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);
