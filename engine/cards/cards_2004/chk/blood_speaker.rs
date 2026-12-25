// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Speaker {3}{B}
//! Creature — Ogre Shaman, 3/2
//!
//! At the beginning of your upkeep, you may sacrifice this creature. If you do, search your library
//! for a Demon card, reveal that card, put it into your hand, then shuffle.
//! Whenever a Demon you control enters, return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 1a5f3ea7f2c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Demon),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BloodSpeaker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(
                Condition::Did,
                &search(you(), Filter::Subtype(Subtype::Demon), Found::RevealToHand),
            ),
        ])),
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Card)),
        (2, Reference::It),
    ])])
    .card();
