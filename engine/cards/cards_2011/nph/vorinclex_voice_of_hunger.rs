// Generated from the card store by `just card header`: notes go below the end marker.
//! Vorinclex, Voice of Hunger {6}{G}{G}
//! Legendary Creature — Phyrexian Praetor, 7/6
//!
//! Trample
//! Whenever you tap a land for mana, add one mana of any type that land produced.
//! Whenever an opponent taps a land for mana, that land doesn't untap during its controller's next
//! untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OPPONENT_TAPS: Trigger = Trigger::tapped_for_mana(
    vellum_card::Subject::A(land()),
    Players::EachOpponent,
);

pub static CARD: CardDef = Printed::VorinclexVoiceOfHunger
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::mana_change(&ManaChange::adds(
            Tapped::Your(land()),
            Added::TypeProduced,
        )),
        Ability::triggered(&OPPONENT_TAPS).effect(&skip_next_untap(Objects::TriggeredOn)),
    ])
    .card();
