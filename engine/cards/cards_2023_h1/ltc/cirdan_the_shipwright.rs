// Generated from the card store by `just card header`: notes go below the end marker.
//! Círdan the Shipwright {3}{G}{U}
//! Legendary Creature — Elf Noble, 3/4
//!
//! Vigilance
//! Secret council — Whenever Círdan enters or attacks, each player secretly votes for a player,
//! then those votes are revealed. Each player draws a card for each vote they received. Each player
//! who received no votes may put a permanent card from their hand onto the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

/// "Each player draws a card for each vote they received."
const DRAWS: Effect = for_each_player(
    each_player(),
    &Effect::Draw {
        player: that_player(),
        count: Amount::VotesReceived,
    },
);

const FROM_HAND: PutOnto = PutOnto {
    objects: those(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

/// "Each player who received no votes may put a permanent card from their hand onto the
/// battlefield." One player is done before the next one is asked, as the ruling says.
const PUTS: Effect = for_each_player(
    Players::WithNumber(NumberRank::NoVotes),
    &sequence(&[
        may_choose_hidden(
            that_player(),
            cards_in(Zone::Hand, &that_player(), Filter::Types(Types::PERMANENT)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&FROM_HAND),
    ]),
);

pub static CARD: CardDef = Printed::CirdanTheShipwright
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS)
        .effect(&Effect::secret_vote_for_players(&sequence(&[DRAWS, PUTS])))])
    .card();
