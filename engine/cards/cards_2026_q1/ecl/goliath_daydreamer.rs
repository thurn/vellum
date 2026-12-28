// Generated from the card store by `just card header`: notes go below the end marker.
//! Goliath Daydreamer {2}{R}{R}
//! Creature — Giant Wizard, 4/4
//!
//! Whenever you cast an instant or sorcery spell from your hand, exile that card with a dream
//! counter on it instead of putting it into your graveyard as it resolves.
//! Whenever this creature attacks, you may cast a spell from among cards you own in exile with
//! dream counters on them without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Cards you own in exile with dream counters on them."
const DREAMED: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[
        Filter::Owned(&Players::You),
        Filter::WithCounter(Some(CounterKind::Dream)),
    ]),
};

pub static CARD: CardDef = Printed::GoliathDaydreamer
    .abilities(&[
        Ability::triggered(&Trigger::casts_from(
            Players::You,
            instant_or_sorcery(),
            Zone::Hand,
        ))
        .effect(&Effect::OnStack(StackEffect::ExileOnResolveWith(
            Objects::TriggeredOnIn(Zone::Stack),
            CounterKind::Dream,
        ))),
        Ability::triggered(&Trigger::ATTACKS).effect(&may_cast_free(you(), DREAMED)),
    ])
    .card();
