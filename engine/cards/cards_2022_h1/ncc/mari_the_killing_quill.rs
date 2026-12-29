// Generated from the card store by `just card header`: notes go below the end marker.
//! Mari, the Killing Quill {1}{B}{B}
//! Legendary Creature — Vampire Assassin, 3/2
//!
//! Whenever a creature an opponent controls dies, exile it with a hit counter on it.
//! Assassins, Mercenaries, and Rogues you control have deathtouch and "Whenever this creature deals
//! combat damage to a player, you may remove a hit counter from a card that player owns in exile.
//! If you do, draw a card and create two Treasure tokens."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "A card that player owns in exile" with a hit counter on it.
const THEIR_HIT_CARDS: Objects = matching(
    &Objects::CardsIn {
        players: &Players::ThatPlayer,
        zones: &[Zone::Exile],
    },
    with_counter(CounterKind::Hit),
);

pub static CARD: CardDef = Printed::MariTheKillingQuill
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ))
        .effect(&sequence(&[
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
            add_counters(those(), CounterKind::Hit, 1),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Assassin),
                    Filter::Subtype(Subtype::Mercenary),
                    Filter::Subtype(Subtype::Rogue),
                ]),
                yours(),
            ])),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_choose(you(), THEIR_HIT_CARDS, Prompt::new(Purpose::Choose).most(1)),
            remove_counters(those(), CounterKind::Hit, 1),
            if_then(
                Condition::Did,
                &sequence(&[draw(you(), 1), create_tokens(you(), &TREASURE, 2)]),
            ),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
