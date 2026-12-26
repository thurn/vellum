// Generated from the card store by `just card header`: notes go below the end marker.
//! Nicol Bolas, Dragon-God {U}{B}{B}{B}{R}
//! Legendary Planeswalker — Bolas, loyalty 4
//!
//! Nicol Bolas has all loyalty abilities of all other planeswalkers on the battlefield.
//! +1: You draw a card. Each opponent exiles a card from their hand or a permanent they control.
//! −3: Destroy target creature or planeswalker.
//! −8: Each opponent who doesn't control a legendary creature or planeswalker loses the game.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The legendary creatures and planeswalkers that the opponent being checked controls.
const THEIR_LEGENDS: Objects = permanents_controlled_by(
    &Players::ThatPlayer,
    Filter::All(&[
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::PLANESWALKER),
        ]),
    ]),
);

pub static CARD: CardDef = Printed::NicolBolasDragonGod
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::ALL_OTHER_PLANESWALKER_LOYALTY_ABILITIES],
        }),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            draw(you(), 1),
            for_each_player(
                each_opponent(),
                &choose(
                    that_player(),
                    Objects::And(
                        &hand_of(&Players::ThatPlayer),
                        &permanents_controlled_by(&Players::ThatPlayer, Filter::Any),
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
            ),
            exile(those()),
        ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-8)).effect(&for_each_player(
            each_opponent(),
            &if_then(
                Condition::Not(&exists(&THEIR_LEGENDS)),
                &lose_game(that_player()),
            ),
        )),
    ])
    .card();
