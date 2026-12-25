// Generated from the card store by `just card header`: notes go below the end marker.
//! Traumatic Revelation {1}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You may choose a creature or battle card from it. If you do,
//! that player discards that card. If you don't, incubate 3. (Create an Incubator token with three
//! +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian
//! artifact creature.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraumaticRevelation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            may_choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Types(Types::CREATURE.union(Types::BATTLE)),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            if_else(
                Condition::Did,
                &discard_cards(those()),
                &Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(3))),
            ),
        ]))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
