// Generated from the card store by `just card header`: notes go below the end marker.
//! Sarkhan, Dragon Ascendant {1}{R}
//! Legendary Creature — Human Druid, 2/2
//!
//! When Sarkhan enters, you may behold a Dragon. If you do, create a Treasure token. (To behold a
//! Dragon, choose a Dragon you control or reveal a Dragon card from your hand.)
//! Whenever a Dragon you control enters, put a +1/+1 counter on Sarkhan. Until end of turn, Sarkhan
//! becomes a Dragon in addition to his other types and gains flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SarkhanDragonAscendant
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &Effect::Keyword(&KeywordEffect::Behold {
                    filter: &Filter::Subtype(Subtype::Dragon),
                }),
            ),
            if_then(if_you_do(), &create_tokens(you(), &TREASURE, 1)),
        ])),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()])),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[
                    Modification::AddSubtype(Subtype::Dragon),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
