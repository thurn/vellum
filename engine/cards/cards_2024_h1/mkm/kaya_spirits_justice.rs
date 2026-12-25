// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya, Spirits' Justice {2}{W}{B}
//! Legendary Planeswalker — Kaya, loyalty 3
//!
//! Whenever one or more creatures you control and/or creature cards in your graveyard are put into
//! exile, you may choose a creature card from among them. Until end of turn, target token you
//! control becomes a copy of it, except it has flying.
//! +2: Surveil 2, then exile a card from a graveyard.
//! +1: Create a 1/1 white and black Spirit creature token with flying.
//! −2: Exile target creature you control. For each other player, exile up to one target creature
//! that player controls.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenWb11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::KayaSpiritsJustice
    .abilities(&[
        Ability::triggered(&Trigger::permanent_or_card_put_into_exile(
            ZoneSet::BATTLEFIELD.union(ZoneSet::GRAVEYARD),
            creature_you_control(),
        ))
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Token,
            yours(),
        ])))
        .effect(&sequence(&[
            may_choose(
                you(),
                matching(&Objects::Carried, creature()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            Effect::BecomeCopy {
                objects: target(),
                of: those(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            },
        ])),
        Ability::loyalty(2)
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[
                surveil(you(), 2),
                sequence(&[
                    choose(
                        you(),
                        Objects::All {
                            zone: Zone::Graveyard,
                            filter: Filter::Any,
                        },
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    exile(those()),
                ]),
            ])),
        Ability::loyalty(1).effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::loyalty(-2)
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(creature()).for_each_opponent(),
            ])
            .effect(&sequence(&[exile(target()), exile(nth_target(1))])),
    ])
    .excepts(&[CopyException(&[CopyChange::AddKeywords(Keywords::FLYING)])])
    .card()
    .creating(&[&SPIRIT]);
