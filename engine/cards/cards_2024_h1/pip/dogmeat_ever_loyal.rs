// Generated from the card store by `just card header`: notes go below the end marker.
//! Dogmeat, Ever Loyal {R}{G}{W}
//! Legendary Creature — Dog, 3/3
//!
//! When Dogmeat enters, mill five cards, then return an Aura or Equipment card from your graveyard
//! to your hand.
//! Whenever a creature you control that's enchanted or equipped attacks, create a Junk token. (It's
//! an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play
//! that card this turn. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;
use vellum_card::{Subject, TriggerEvent};

/// "A creature you control that's enchanted or equipped", by anyone's Aura or Equipment.
const ATTACKER: Filter = Filter::All(&[
    Filter::AnyOf(&[Filter::Enchanted { ours: false }, Filter::Equipped]),
    creature(),
    yours(),
]);

pub static CARD: CardDef = Printed::DogmeatEverLoyal
    .abilities(&[
        when_enters(&sequence(&[
            mill(you(), 5),
            sequence(&[
                choose(
                    you(),
                    cards_in(
                        Zone::Graveyard,
                        &you(),
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::Subtype(Subtype::Equipment),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
        ])),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::A(ATTACKER)))
            .effect(&create_tokens(you(), &JUNK, 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&JUNK]);
