// Generated from the card store by `just card header`: notes go below the end marker.
//! Diplomacy of the Wastes {2}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card. If you control a Warrior, that player loses 2 life.
// End of the generated card header.
// Provisional (unread 9743d1ab6f8b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiplomacyOfTheWastes
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Warrior),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &lose_life(target_player(), 2),
            ),
        ]))])
    .card();
