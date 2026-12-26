// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, Death Mage {4}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 4
//!
//! +1: Return up to one target creature card from your graveyard to your hand.
//! −3: Destroy target creature. Its controller loses 2 life.
//! −7: Target opponent loses 2 life for each creature card in their graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::LilianaDeathMage
    .abilities(&[
        Ability::loyalty(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::loyalty(-3)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                destroy(target()),
                lose_life(controller_of(target()), 2),
            ])),
        Ability::loyalty(-7)
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &target_player(),
                        Filter::Types(Types::CREATURE),
                    )),
                ),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
