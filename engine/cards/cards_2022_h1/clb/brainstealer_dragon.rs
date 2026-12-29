// Generated from the card store by `just card header`: notes go below the end marker.
//! Brainstealer Dragon {5}{B}{B}
//! Creature — Dragon Horror, 6/6
//!
//! Flying
//! At the beginning of your end step, exile the top card of each opponent's library. You may play
//! those cards for as long as they remain exiled. If you cast a spell this way, you may spend mana
//! as though it were mana of any color to cast it.
//! Whenever a nonland permanent an opponent owns enters the battlefield under your control, they
//! lose life equal to its mana value.
// End of the generated card header.

use crate::prelude::*;

const THEIRS_UNDER_YOU: Filter =
    Filter::All(&[nonland(), yours(), Filter::Not(&Filter::OwnedByController)]);

pub static CARD: CardDef = Printed::BrainstealerDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            exile(top_of_library(&Players::EachOpponent, 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played().any_color(),
            ),
        ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(THEIRS_UNDER_YOU),
        ))
        .effect(&Effect::LoseLife {
            player: Players::OwnerOf(Objects::TriggeredOn),
            amount: Amount::ManaValue(Objects::TriggeredOn),
        }),
    ])
    .card();
