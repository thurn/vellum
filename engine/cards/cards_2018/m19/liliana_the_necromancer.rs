// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, the Necromancer {3}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 4
//!
//! +1: Target player loses 2 life.
//! −1: Return target creature card from your graveyard to your hand.
//! −7: Destroy up to two target creatures. Put up to two creature cards from graveyards onto the
//! battlefield under your control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianaTheNecromancer
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::player())
            .effect(&lose_life(target_player(), 2)),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::loyalty(-7))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                destroy(target()),
                Effect::ChooseCards {
                    player: you(),
                    among: cards_in(
                        Zone::Graveyard,
                        &each_player(),
                        Filter::Types(Types::CREATURE),
                    ),
                    count: Amount::Fixed(2),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
                },
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ])),
    ])
    .card();
