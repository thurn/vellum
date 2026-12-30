// Generated from the card store by `just card header`: notes go below the end marker.
//! Hordewing Skaab {4}{U}
//! Creature — Zombie Horror, 3/3
//!
//! Flying
//! Other Zombies you control have flying.
//! Whenever one or more Zombies you control deal combat damage to one or more of your opponents,
//! you may draw cards equal to the number of opponents dealt damage this way. If you do, discard
//! that many cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Dealing;
/// "The number of opponents dealt damage this way".
const DAMAGED: Amount = Amount::PlayersWho(Players::DamagedOpponents, &Condition::All(&[]));

pub static CARD: CardDef = Printed::HordewingSkaab
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::sources_damage_players(
            Filter::All(&[
                Filter::Subtype(Subtype::Zombie),
                Filter::Whose(&Players::You),
            ]),
            Players::EachOpponent,
            Dealing::Combat,
        ))
        .effect(&sequence(&[
            may(
                you(),
                &Effect::Draw {
                    player: you(),
                    count: DAMAGED,
                },
            ),
            if_then(
                if_you_do(),
                &Effect::Discard {
                    player: you(),
                    count: DAMAGED,
                },
            ),
        ])),
    ])
    .card();
