// Generated from the card store by `just card header`: notes go below the end marker.
//! Light-Paws, Emperor's Voice {1}{W}
//! Legendary Creature — Fox Advisor, 2/2
//!
//! Whenever an Aura you control enters, if you cast it, you may search your library for an Aura
//! card with mana value less than or equal to that Aura and with a different name than each Aura
//! you control, put that card onto the battlefield attached to Light-Paws, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_AURA: Filter = Filter::All(&[Filter::Subtype(Subtype::Aura), yours()]);

const YOUR_AURAS: Objects = permanents(YOUR_AURA);

/// "An Aura card with mana value less than or equal to that Aura and with a different name than
/// each Aura you control".
const FOUND: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    ),
    Filter::Not(&Filter::SameNameAs(&YOUR_AURAS)),
]);

pub static CARD: CardDef = Printed::LightPawsEmperorsVoice
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(YOUR_AURA),
    ))
    .only_if(&Condition::Cast(Objects::TriggeredOn))
    .effect(&may(
        you(),
        &search(you(), FOUND, Found::OntoBattlefieldAttachedToThis),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Light-Paws still searches when the Aura that triggered it has been destroyed",
    )
    .interaction(&[Card::Pacifism, Card::Disenchant, Card::Rancor])
    .hand(P0, &[Card::Pacifism, Card::Disenchant])
    .battlefield(
        P0,
        &[
            Card::LightPawsEmperorsVoice,
            Prop::Vanilla,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
        ],
    )
    .library(P0, &[Card::Rancor])
    .actions(&[
        ME.casts(Card::Pacifism),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.casts(Card::Disenchant),
        Resolve,
        Resolve,
        ME.yes(),
        ME.picks_up_to(Card::Rancor),
        ME.controls(Card::Rancor, 1),
        ME.pt(Card::LightPawsEmperorsVoice, 4, 2),
    ])];
}
