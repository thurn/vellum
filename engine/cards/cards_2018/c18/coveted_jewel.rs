// Generated from the card store by `just card header`: notes go below the end marker.
//! Coveted Jewel {6}
//! Artifact
//!
//! When this artifact enters, draw three cards.
//! {T}: Add three mana of any one color.
//! Whenever one or more creatures an opponent controls attack you and aren't blocked, that player
//! draws three cards and gains control of this artifact. Untap it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever one or more creatures an opponent controls attack you and aren't blocked."
const NOBODY_BLOCKED: Trigger = Trigger::one_or_more_unblocked_attack_you(Filter::All(&[
    creature(),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::CovetedJewel
    .abilities(&[
        when_enters(&draw(you(), 3)),
        Ability::tap_for_mana(ManaSet::any_color(3)),
        Ability::triggered(&NOBODY_BLOCKED).effect(&sequence(&[
            draw(that_player(), 3),
            modify(
                this(),
                &[Modification::ControlBy(&Players::ThatPlayer)],
                Duration::Indefinite,
            ),
            Effect::Untap(this()),
        ])),
    ])
    .card();
