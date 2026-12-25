// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk, Unleashed {2}{G}{G}
//! Legendary Planeswalker — Garruk, loyalty 4
//!
//! +1: Up to one target creature gets +3/+3 and gains trample until end of turn.
//! −2: Create a 3/3 green Beast creature token. Then if an opponent controls more creatures than
//! you, put a loyalty counter on Garruk.
//! −7: You get an emblem with "At the beginning of your end step, you may search your library for a
//! creature card, put it onto the battlefield, then shuffle."
// End of the generated card header.
// Provisional (unread f876f655579f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Garruk, Unleashed
static BEAST: CardDef = Token::BeastToken.card();
pub static EMBLEM: CardDef = card(
    "Garruk, Unleashed Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&may(
            you(),
            &search(
                you(),
                Filter::Types(Types::CREATURE),
                Found::OntoBattlefield,
            ),
        )),
    ])],
);

pub static CARD: CardDef = Printed::GarrukUnleashed
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-2))
            .joined(&[vellum_card::Join::StopThen])
            .effect(&sequence(&[
                create_tokens(you(), &BEAST, 1),
                if_then(
                    Condition::Compare(
                        Amount::Most(
                            Players::EachOpponent,
                            &Amount::Count(&permanents(Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                            ]))),
                        ),
                        Comparison::MoreThan,
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]))),
                    ),
                    &add_counters(this(), CounterKind::Loyalty, 1),
                ),
            ])),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&BEAST, &EMBLEM]);
