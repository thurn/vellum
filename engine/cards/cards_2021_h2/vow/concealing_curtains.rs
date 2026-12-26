// Generated from the card store by `just card header`: notes go below the end marker.
//! Concealing Curtains {B}
//! Creature — Wall, 0/4
//!
//! Defender
//! {2}{B}: Transform this creature. Activate only as a sorcery.
//!
//! Revealing Eye
//! Creature — Eye Horror, 3/4
//!
//! Menace
//! When this creature transforms into Revealing Eye, target opponent reveals their hand. You may
//! choose a nonland card from it. If you do, that player discards that card, then draws a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = card_with_shape(
    Card::ConcealingCurtains,
    PrintedShape::ConcealingCurtains,
    &[
        Printed::ConcealingCurtains
            .keywords(Keywords::DEFENDER)
            .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
                .effect(&transform(this()))
                .as_a_sorcery()]),
        Printed::RevealingEye
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::triggered(&Trigger::transforms(Subject::This))
                .target(&TargetSpec::opponent())
                .effect(&sequence(&[
                    reveal(hand_of(&target_player())),
                    may_choose(
                        you(),
                        cards_in(Zone::Hand, &target_player(), nonland()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    discard_cards(those()),
                    if_then(Condition::Did, &draw(target_player(), 1)),
                ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
