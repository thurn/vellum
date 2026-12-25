// Generated from the card store by `just card header`: notes go below the end marker.
//! Metamorphic Blast {U}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — Until end of turn, target creature becomes a white Rabbit with base power and toughness
//!   0/1.
//! + {3} — Target player draws two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MetamorphicBlast
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::SetColors(Colors::WHITE),
                    Modification::SetSubtype(Subtype::Rabbit),
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        )
        .costed(mana("{1}"), None),
        Mode::new(&draw(target_player(), 2), &[TargetSpec::player()]).costed(mana("{3}"), None),
    ]))])
    .card();
