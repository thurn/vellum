// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Twister {R}{R}{G}
//! Creature — Elemental, 2/5
//!
//! {1}{R}, Discard a land card: This creature deals 2 damage to any target.
//! {G}: Return a tapped land you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 49eea1edbc94, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingTwister
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::discard(Filter::Types(Types::LAND))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::All(&[Filter::Types(Types::LAND), Filter::Tapped]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();
