// Generated from the card store by `just card header`: notes go below the end marker.
//! Gollum, Silent Slinker {3}{B}
//! Legendary Creature — Halfling Horror, 4/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//!
//! Meager Meal {B}
//! Sorcery — Adventure
//!
//! Put a +1/+1 counter on up to one target creature. Target player gains 2 life. (Then exile this
//! card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread 3acc1b62ba06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GollumSilentSlinker,
    PrintedShape::GollumSilentSlinker,
    &[
        Printed::GollumSilentSlinker.keywords(Keywords::MENACE),
        Printed::MeagerMeal.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
                TargetSpec::player(),
            ])
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                gain_life(nth_target_player(1), 2),
            ]))]),
    ],
);
