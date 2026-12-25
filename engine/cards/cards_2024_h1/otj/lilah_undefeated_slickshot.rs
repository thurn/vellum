// Generated from the card store by `just card header`: notes go below the end marker.
//! Lilah, Undefeated Slickshot {1}{U}{R}
//! Legendary Creature — Human Rogue, 3/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever you cast a multicolored instant or sorcery spell from your hand, exile that spell
//! instead of putting it into your graveyard as it resolves. If you do, it becomes plotted. (You
//! may cast it as a sorcery on a later turn without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilahUndefeatedSlickshot
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::casts_from(
            Players::You,
            Filter::All(&[Filter::Multicolored, instant_or_sorcery()]),
            Zone::Hand,
        ))
        .effect(&Effect::OnStack(StackEffect::PlotAsResolves(
            Objects::TriggeredOnIn(Zone::Stack),
        ))),
    ])
    .card();
