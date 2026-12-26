// Generated from the card store by `just card header`: notes go below the end marker.
//! Nylea's Intervention {X}{G}{G}
//! Sorcery
//!
//! Choose one —
//! • Search your library for up to X land cards, reveal them, put them into your hand, then
//! shuffle.
//! • Nylea's Intervention deals twice X damage to each creature with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyleasIntervention
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Search {
                player: you(),
                filter: Filter::Types(Types::LAND),
                count: Amount::X,
                found: Found::RevealToHand,
            },
            &[],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]))),
                amount: Amount::Times(2, &Amount::X),
            },
            &[],
        ),
    ]))])
    .card();
