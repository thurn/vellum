// Generated from the card store by `just card header`: notes go below the end marker.
//! Roon of the Hidden Realm {2}{G}{W}{U}
//! Legendary Creature — Rhino Soldier, 4/4
//!
//! Vigilance, trample
//! {2}, {T}: Exile another target creature. Return that card to the battlefield under its owner's
//! control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread fd5079f2f859, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoonOfTheHiddenRealm
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
