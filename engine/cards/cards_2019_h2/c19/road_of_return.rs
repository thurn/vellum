// Generated from the card store by `just card header`: notes go below the end marker.
//! Road of Return {G}{G}
//! Sorcery
//!
//! Choose one —
//! • Return target permanent card from your graveyard to your hand.
//! • Put your commander into your hand from the command zone.
//! Entwine {2} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoadOfReturn
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                yours(),
            ]))],
        ),
        Mode::new(&PUT_YOUR_COMMANDER_INTO_YOUR_HAND, &[]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}"),
        parts: &[],
    }])
    .card();
