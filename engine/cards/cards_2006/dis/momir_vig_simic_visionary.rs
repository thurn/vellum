// Generated from the card store by `just card header`: notes go below the end marker.
//! Momir Vig, Simic Visionary {3}{G}{U}
//! Legendary Creature — Elf Wizard, 2/2
//!
//! Whenever you cast a green creature spell, you may search your library for a creature card,
//! reveal it, then shuffle and put that card on top.
//! Whenever you cast a blue creature spell, reveal the top card of your library. If it's a creature
//! card, put that card into your hand.
// End of the generated card header.
// Provisional (unread 4462342144d5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ])
    },
);
const TRIGGER_1: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]) },
);

pub static CARD: CardDef = Printed::MomirVigSimicVisionary
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&may(
            you(),
            &search(
                you(),
                Filter::Types(Types::CREATURE),
                Found::RevealOnTopAfterShuffle,
            ),
        )),
        Ability::triggered(&TRIGGER_1).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            if_then(
                Condition::Is(those(), Filter::Types(Types::CREATURE)),
                &return_to_hand(those()),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Card)),
        ]),
        Wording::of(1).refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Card)),
        ]),
    ])
    .card();
