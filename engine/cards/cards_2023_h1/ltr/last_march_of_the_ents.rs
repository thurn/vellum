// Generated from the card store by `just card header`: notes go below the end marker.
//! Last March of the Ents {6}{G}{G}
//! Sorcery
//!
//! This spell can't be countered.
//! Draw cards equal to the greatest toughness among creatures you control, then put any number of
//! creature cards from your hand onto the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastMarchOfTheEnts
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::spell().effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Greatest(
                    Stat::Toughness,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            },
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Look)
                        .any_number()
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
