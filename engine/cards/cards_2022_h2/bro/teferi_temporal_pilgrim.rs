// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi, Temporal Pilgrim {3}{U}{U}
//! Legendary Planeswalker — Teferi, loyalty 4
//!
//! Whenever you draw a card, put a loyalty counter on Teferi.
//! 0: Draw a card.
//! −2: Create a 2/2 blue Spirit creature token with vigilance and "Whenever you draw a card, put a
//! +1/+1 counter on this token."
//! −12: Target opponent chooses a permanent they control and returns it to its owner's hand. Then
//! they shuffle each nonland permanent they control into its owner's library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

// Token printings as made by: Teferi, Temporal Pilgrim
static SPIRIT: CardDef = Token::SpiritToken
    .keywords(Keywords::VIGILANCE)
    .abilities(
        &[
            Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
                this(),
                CounterKind::PlusOne,
                1,
            )),
        ],
    )
    .card();

pub static CARD: CardDef = Printed::TeferiTemporalPilgrim
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            this(),
            CounterKind::Loyalty,
            1,
        )),
        Ability::activated(Cost::loyalty(0)).effect(&draw(you(), 1)),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::activated(Cost::loyalty(-12))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose(
                    target_player(),
                    permanents_controlled_by(&Players::Target(SpecIx::new(0)), Filter::Any),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                return_to_hand(those()),
                shuffle_into(
                    target_player(),
                    permanents_controlled_by(&Players::Target(SpecIx::new(0)), nonland()),
                ),
            ])),
    ])
    .card()
    .creating(&[&SPIRIT]);
