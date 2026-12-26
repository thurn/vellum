// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckoner Shakedown {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You may choose a nonland card from it. If you do, that
//! player discards that card. If you don't, put two +1/+1 counters on a creature or Vehicle you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_VEHICLE: Filter = Filter::All(&[
    Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Vehicle)]),
    yours(),
]);

pub static CARD: CardDef = Printed::ReckonerShakedown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            may_choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Not(&land())),
                Prompt::new(Purpose::Choose).most(1),
            ),
            if_else(
                Condition::Did,
                &discard_cards(those()),
                &sequence(&[
                    choose(
                        you(),
                        permanents(CREATURE_OR_VEHICLE),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    add_counters(those(), CounterKind::PlusOne, 2),
                ]),
            ),
        ]))])
    .card();
