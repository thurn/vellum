// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Bears {1}{G}
//! Creature — Bear Spirit, 3/3
//!
//! Whenever this creature attacks, if defending player controls no black nontoken permanents, it
//! doesn't untap during your next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralBears
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::All(&[Filter::Not(&Filter::Token), Filter::Colors(Colors::BLACK)]),
            )),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&Effect::Keyword(&KeywordEffect::NextTime(
            NextTime::SkipUntapOf {
                objects: this(),
                player: you(),
            },
        )))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
