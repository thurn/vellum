// Generated from the card store by `just card header`: notes go below the end marker.
//! Muerra, Trash Tactician {1}{R}{G}
//! Legendary Creature — Raccoon Warrior, 2/4
//!
//! At the beginning of your first main phase, add {R} or {G} for each Raccoon you control.
//! Whenever you expend 4, you gain 3 life. (You expend 4 as you spend your fourth total mana to
//! cast spells during a turn.)
//! Whenever you expend 8, exile the top two cards of your library. Until the end of your next turn,
//! you may play those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuerraTrashTactician
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &Effect::Mana(ManaGain::InAnyCombination {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Raccoon),
                    yours(),
                ]))),
                colors: Colors::RED.union(Colors::GREEN),
            }),
        ),
        Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&gain_life(you(), 3)),
        Ability::triggered(&Trigger::expends(Players::You, 8)).effect(&sequence(&[
            exile(top_of_library(&Players::You, 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
