// Generated from the card store by `just card header`: notes go below the end marker.
//! Shield Mare {1}{W}{W}
//! Creature — Horse, 2/3
//!
//! This creature can't be blocked by red creatures.
//! When this creature enters or becomes the target of a spell or ability an opponent controls, you
//! gain 3 life.
// End of the generated card header.
// Provisional (unread 7524df454c55, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = gain_life(you(), 3);

pub static CARD: CardDef = Printed::ShieldMare
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Colors(Colors::RED)),
        )),
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::This,
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&JOINED_EFFECT_0)
        .in_paragraph_before(),
    ])
    .card();
