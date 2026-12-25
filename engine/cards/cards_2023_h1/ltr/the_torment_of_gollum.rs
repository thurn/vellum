// Generated from the card store by `just card header`: notes go below the end marker.
//! The Torment of Gollum {3}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose a nonland card from it. That player discards that
//! card.
//! Amass Orcs 2. (Put two +1/+1 counters on an Army you control. It's also an Orc. If you don't
//! control an Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (unread 6c948f81067d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheTormentOfGollum
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(
                    Zone::Hand,
                    &target_player(),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
            amass(crate::tokens::ORCS, 2),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::Stop, Join::Stop])
        .refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Card)),
        ])])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
