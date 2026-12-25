// Generated from the card store by `just card header`: notes go below the end marker.
//! Maestros Charm {U}{B}{R}
//! Instant
//!
//! Choose one —
//! • Look at the top five cards of your library. Put one of those cards into your hand and the rest
//! into your graveyard.
//! • Each opponent loses 3 life and you gain 3 life.
//! • Maestros Charm deals 5 damage to target creature or planeswalker.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaestrosCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Dig {
                player: you(),
                library: None,
                look: Amount::Fixed(5),
                take: taken_into_hand(1),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Graveyard,
            },
            &[],
        ),
        Mode::new(
            &sequence(&[lose_life(each_opponent(), 3), gain_life(you(), 3)]),
            &[],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            &[TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::PLANESWALKER),
            ))],
        ),
    ]))])
    .card();
