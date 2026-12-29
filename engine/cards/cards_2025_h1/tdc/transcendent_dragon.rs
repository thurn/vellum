// Generated from the card store by `just card header`: notes go below the end marker.
//! Transcendent Dragon {4}{U}{U}
//! Creature — Dragon, 4/3
//!
//! Flash
//! Flying
//! When this creature enters, if you cast it, counter target spell. If that spell is countered this
//! way, exile it instead of putting it into its owner's graveyard, then you may cast it without
//! paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranscendentDragon
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&sequence(&[
        counter_and_exile(target()),
        Effect::Choice(ChoiceEffect::CastCounteredInExile),
    ]))
    .only_if(&Condition::Cast(Objects::This))
    .target(&TargetSpec::spell())])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Then])])
    .card();
