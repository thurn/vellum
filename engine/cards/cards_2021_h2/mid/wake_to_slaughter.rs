// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake to Slaughter {3}{B}{R}
//! Sorcery
//!
//! Choose up to two target creature cards in your graveyard. An opponent chooses one of them.
//! Return that card to your hand. Return the other to the battlefield under your control. It gains
//! haste. Exile it at the beginning of the next end step.
//! Flashback {4}{B}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN_CARDS: Objects = target();

static OTHER_RETURNS: PutOnto =
    onto_battlefield_under(Objects::ExceptThose(&CHOSEN_CARDS), Players::You);
pub static CARD: CardDef = Printed::WakeToSlaughter
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
            ))
            .effect(&sequence(&[
                choose(
                    Players::EachOpponent,
                    target(),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                return_to_hand(those()),
                put_onto_battlefield(&OTHER_RETURNS),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{B}{R}"),
        parts: &[],
    }])
    .card();
