// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenloft Adventurer {3}{B}
//! Creature — Human Rogue Assassin, 3/4
//!
//! When this creature enters, you take the initiative.
//! If a creature an opponent controls would die, instead exile it and put a hit counter on it.
//! Whenever this creature attacks, if you've completed a dungeon, defending player loses 1 life for
//! each card they own in exile with a hit counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature an opponent controls" that would die (see CR 700.4).
const DYING: Filter = Filter::All(&[
    Filter::InZone(Zone::Battlefield),
    creature(),
    Filter::Whose(&Players::EachOpponent),
]);

/// "Each card they own in exile with a hit counter on it", of the defending player.
const THEIR_HIT_CARDS: Objects = matching(
    &Objects::CardsIn {
        players: &Players::DefendingPlayer,
        zones: &[Zone::Exile],
    },
    with_counter(CounterKind::Hit),
);

pub static CARD: CardDef = Printed::RavenloftAdventurer
    .abilities(&[
        when_enters(&take_initiative(you())),
        Ability::replacing(&Replacement::put_into_with_counter(
            &DYING,
            Zone::Graveyard,
            Zone::Exile,
            CounterKind::Hit,
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::CompletedDungeon(Players::You))
            .effect(&Effect::LoseLife {
                player: Players::DefendingPlayer,
                amount: Amount::Count(&THEIR_HIT_CARDS),
            }),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
