// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverback Elder {2}{G}{G}{G}
//! Creature — Ape Shaman, 5/7
//!
//! Whenever you cast a creature spell, choose one —
//! • Destroy target artifact or enchantment.
//! • Look at the top five cards of your library. You may put a land card from among them onto the
//! battlefield tapped. Put the rest on the bottom of your library in a random order.
//! • You gain 4 life.
// End of the generated card header.
// Provisional (unread 67504e82679a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverbackElder
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .choosing(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            )],
        ),
        Mode::new(
            &dig_choose(
                you(),
                5,
                &Choose {
                    count: 1,
                    up_to: true,
                    filter: Filter::Types(Types::LAND),
                    to: PutTo::Battlefield { tapped: true },
                    different: None,
                },
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
            &[],
        ),
        Mode::new(&gain_life(you(), 4), &[]),
    ]))])
    .card();
