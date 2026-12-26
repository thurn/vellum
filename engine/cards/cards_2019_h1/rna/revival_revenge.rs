// Generated from the card store by `just card header`: notes go below the end marker.
//! Revival {W/B}{W/B}
//! Sorcery
//!
//! Return target creature card with mana value 3 or less from your graveyard to the battlefield.
//!
//! Revenge {4}{W}{B}
//! Sorcery
//!
//! Double your life total. Target opponent loses half their life, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RevivalRevenge,
    PrintedShape::Revival,
    &[
        Printed::Revival.abilities(&[Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
                mana_value_at_most(3),
            ])))
            .effect(&return_to_battlefield(target()))]),
        Printed::Revenge.abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                set_life(you(), Amount::Times(2, &Amount::Life(you()))),
                Effect::LoseLife {
                    player: target_player(),
                    amount: Amount::Half {
                        of: &Amount::Life(target_player()),
                        round_up: true,
                    },
                },
            ]))]),
    ],
);
