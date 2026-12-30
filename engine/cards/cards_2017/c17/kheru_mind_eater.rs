// Generated from the card store by `just card header`: notes go below the end marker.
//! Kheru Mind-Eater {2}{B}
//! Creature — Vampire, 1/3
//!
//! Menace
//! Whenever this creature deals combat damage to a player, that player exiles a card from their
//! hand face down.
//! You may look at cards exiled with this creature, and you may play lands and cast spells from
//! among those cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KheruMindEater
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose(
                that_player(),
                cards_in(Zone::Hand, &Players::ThatPlayer, Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinked(those()),
            )),
        ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LookAtExiledWithThis,
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastExiledWithThis {
                flash: false,
                any_mana: false,
                lands: true,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();
