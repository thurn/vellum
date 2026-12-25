// Generated from the card store by `just card header`: notes go below the end marker.
//! Greasefang, Okiba Boss {1}{W}{B}
//! Legendary Creature — Rat Pilot, 4/3
//!
//! At the beginning of combat on your turn, return target Vehicle card from your graveyard to the
//! battlefield. It gains haste. Return it to its owner's hand at the beginning of your next end
//! step.
// End of the generated card header.
// Provisional (unread 2c3fa97d3d17, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Objects;

pub static CARD: CardDef = Printed::GreasefangOkibaBoss
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Vehicle),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
            .effect(&return_to_hand(Objects::Carried)),
    ])
    .card();
