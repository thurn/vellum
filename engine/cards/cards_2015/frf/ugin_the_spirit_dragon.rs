// Generated from the card store by `just card header`: notes go below the end marker.
//! Ugin, the Spirit Dragon {8}
//! Legendary Planeswalker — Ugin, loyalty 7
//!
//! +2: Ugin deals 3 damage to any target.
//! −X: Exile each permanent with mana value X or less that's one or more colors.
//! −10: You gain 7 life, draw seven cards, then put up to seven permanent cards from your hand onto
//! the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::UginTheSpiritDragon
    .abilities(&[
        Ability::loyalty(2)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::activated(Cost::loyalty_x()).effect(&exile(permanents(Filter::All(&[
            mana_value_at_most_x(),
            Filter::Colored,
        ])))),
        Ability::loyalty(-10).effect(&sequence(&[
            gain_life(you(), 7),
            draw(you(), 7),
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::PERMANENT)),
                Prompt::new(Purpose::Look)
                    .most(7)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ])),
    ])
    .card();
