// Generated from the card store by `just card header`: notes go below the end marker.
//! Breaching Dragonstorm {4}{R}
//! Enchantment
//!
//! When this enchantment enters, exile cards from the top of your library until you exile a nonland
//! card. You may cast it without paying its mana cost if that spell's mana value is 8 or less. If
//! you don't, put that card into your hand.
//! When a Dragon you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGON_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()])),
);

pub static CARD: CardDef = Printed::BreachingDragonstorm
    .abilities(&[
        when_enters(&Effect::ExileUntil {
            player: Players::You,
            matching: ExileMatch::Card {
                filter: nonland(),
                below: None,
            },
            when_found: &for_each_object(
                those(),
                &sequence(&[
                    Effect::MayCast {
                        player: Players::You,
                        card: Objects::Each,
                        terms: &CastTerms::FREE,
                        free_below: Some(Amount::Fixed(9)),
                        copy: false,
                        any_number: false,
                        face: CastFace::Up,
                        within_x: false,
                        instead: None,
                    },
                    if_then(
                        Condition::Not(&Condition::Did),
                        &return_to_hand(Objects::Each),
                    ),
                ]),
            ),
        }),
        Ability::triggered(&DRAGON_ENTERS).effect(&return_to_hand(this())),
    ])
    .card();
