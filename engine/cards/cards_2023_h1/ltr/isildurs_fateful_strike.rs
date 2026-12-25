// Generated from the card store by `just card header`: notes go below the end marker.
//! Isildur's Fateful Strike {2}{B}{B}
//! Legendary Instant
//!
//! (You may cast a legendary instant only if you control a legendary creature or planeswalker.)
//! Destroy target creature. If its controller has more than four cards in hand, they exile cards
//! from their hand equal to the difference.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

const ITS_CONTROLLER: Players = Players::ControllerOf(target());
const THEIR_CARDS: Amount = Amount::Count(&hand_of(&ITS_CONTROLLER));

pub static CARD: CardDef = Printed::IsildursFatefulStrike
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Compare(THEIR_CARDS, Comparison::MoreThan, Amount::Fixed(4)),
                &sequence(&[
                    Effect::ChooseCards {
                        player: ITS_CONTROLLER,
                        among: hand_of(&ITS_CONTROLLER),
                        count: Amount::Difference(&THEIR_CARDS, &Amount::Fixed(4)),
                        limit: PickLimit::Exactly,
                        prompt: Prompt::new(Purpose::Choose).places(Place::Exile, Place::None),
                    },
                    exile(those()),
                ]),
            ),
        ]))])
    .card();
