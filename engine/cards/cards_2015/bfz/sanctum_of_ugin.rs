// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum of Ugin
//! Land
//!
//! {T}: Add {C}.
//! Whenever you cast a colorless spell with mana value 7 or greater, you may sacrifice this land.
//! If you do, search your library for a colorless creature card, reveal it, put it into your hand,
//! then shuffle.
// End of the generated card header.
// Provisional (unread 972cb70dcece, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[Filter::Colorless, mana_value_at_least(7)]) },
);

pub static CARD: CardDef = Printed::SanctumOfUgin
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(
                Condition::Did,
                &search(
                    you(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colorless]),
                    Found::RevealToHand,
                ),
            ),
        ])),
    ])
    .card();
