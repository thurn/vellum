// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf of the Secret Fire {1}{U}{R}{W}
//! Legendary Creature — Avatar Wizard, 3/4
//!
//! Whenever you cast an instant or sorcery spell from your hand during an opponent's turn, exile
//! that card with three time counters on it instead of putting it into your graveyard as it
//! resolves. Then if the exiled card doesn't have suspend, it gains suspend. (At the beginning of
//! your upkeep, remove a time counter. When the last is removed, you may play it without paying its
//! mana cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GandalfOfTheSecretFire
    .abilities(&[Ability::triggered(&Trigger::casts_from(
        Players::You,
        instant_or_sorcery(),
        Zone::Hand,
    ))
    .triggers_while(&Condition::TurnOf(Players::EachOpponent))
    .effect(&Effect::OnStack(StackEffect::SuspendAsResolves(
        Objects::TriggeredOnIn(Zone::Stack),
        3,
    )))])
    .card();
