// Generated from the card store by `just card header`: notes go below the end marker.
//! Etrata, the Silencer {2}{U}{B}
//! Legendary Creature — Vampire Assassin, 3/5
//!
//! Etrata can't be blocked.
//! Whenever Etrata deals combat damage to a player, exile target creature that player controls and
//! put a hit counter on that card. That player loses the game if they own three or more exiled
//! cards with hit counters on them. Etrata's owner shuffles Etrata into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Read for the damaged player in "you"'s place: a filter can't name "that player" itself.
const HIT_CARDS: Amount = Amount::Most(
    Players::ThatPlayer,
    &Amount::Count(&Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[Filter::Owned(&Players::You), with_counter(CounterKind::Hit)]),
    }),
);

pub static CARD: CardDef = Printed::EtrataTheSilencer
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::creature().that_player_controls())
            .effect(&sequence(&[
                exile(target()),
                add_counters(those(), CounterKind::Hit, 1),
                if_then(
                    Condition::Compare(HIT_CARDS, Comparison::AtLeast, Amount::Fixed(3)),
                    &lose_game(that_player()),
                ),
                shuffle_into(Players::OwnerOf(this()), this()),
            ])),
    ])
    .card();
