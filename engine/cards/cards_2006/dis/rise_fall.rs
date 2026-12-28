// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise {U}{B}
//! Sorcery
//!
//! Return target creature card from a graveyard and target creature on the battlefield to their
//! owners' hands.
//!
//! Fall {B}{R}
//! Sorcery
//!
//! Target player reveals two cards at random from their hand, then discards each nonland card
//! revealed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RiseFall,
    PrintedShape::Rise,
    &[
        Printed::Rise.abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::one(TargetKind::GraveyardCard, Filter::Types(Types::CREATURE)),
                TargetSpec::creature(),
            ])
            .effect(&return_to_hand(Objects::And(&target(), &nth_target(1))))]),
        Printed::Fall.abilities(&[Ability::spell().target(&TargetSpec::player()).effect(
            &sequence(&[
                choose_random_up_to(hand_of(&target_player()), Amount::Fixed(2)),
                reveal(those()),
                discard_cards(matching(&Objects::Those, nonland())),
            ]),
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
