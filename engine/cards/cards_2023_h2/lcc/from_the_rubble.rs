// Generated from the card store by `just card header`: notes go below the end marker.
//! From the Rubble {4}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! At the beginning of your end step, return target creature card of the chosen type from your
//! graveyard to the battlefield with a finality counter on it. (If a creature with a finality
//! counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (unread 5aca8c44a752, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::FromTheRubble
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
