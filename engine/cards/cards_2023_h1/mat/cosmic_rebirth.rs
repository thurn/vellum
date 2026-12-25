// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmic Rebirth {1}{G}{W}
//! Instant
//!
//! Choose target permanent card in your graveyard. If it has mana value 3 or less, you may put it
//! onto the battlefield. If you don't put it onto the battlefield, put it into your hand.
//! You gain 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CosmicRebirth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::PERMANENT),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            if_else(
                Condition::Is(target(), mana_value_at_most(3)),
                &sequence(&[
                    may(you(), &put_onto_battlefield(&onto_battlefield(target()))),
                    if_then(Condition::Not(&Condition::Did), &return_to_hand(target())),
                ]),
                &return_to_hand(target()),
            ),
            gain_life(you(), 3),
        ]))])
    .card();
