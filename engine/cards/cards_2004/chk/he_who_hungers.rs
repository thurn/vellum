// Generated from the card store by `just card header`: notes go below the end marker.
//! He Who Hungers {4}{B}
//! Legendary Creature — Spirit, 3/2
//!
//! Flying
//! {1}, Sacrifice a Spirit: Target opponent reveals their hand. You choose a card from it. That
//! player discards that card. Activate only as a sorcery.
//! Soulshift 4 (When this creature dies, you may return target Spirit card with mana value 4 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeWhoHungers
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Spirit))],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ])),
        Ability::soulshift(4),
    ])
    .card();
