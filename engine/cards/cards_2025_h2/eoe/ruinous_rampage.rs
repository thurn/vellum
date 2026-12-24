// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruinous Rampage {1}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Ruinous Rampage deals 3 damage to each opponent.
//! • Exile all artifacts with mana value 3 or less.
// End of the generated card header.
// Provisional (unread 29bdf6940925, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinousRampage
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(3),
            },
            &[],
        ),
        Mode::new(
            &exile(permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                mana_value_at_most(3),
            ]))),
            &[],
        ),
    ]))])
    .card();
