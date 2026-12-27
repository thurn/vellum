// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani Steadfast {3}{W}
//! Legendary Planeswalker — Ajani, loyalty 4
//!
//! +1: Until end of turn, up to one target creature gets +1/+1 and gains first strike, vigilance,
//! and lifelink.
//! −2: Put a +1/+1 counter on each creature you control and a loyalty counter on each other
//! planeswalker you control.
//! −7: You get an emblem with "If a source would deal damage to you or a planeswalker you control,
//! prevent all but 1 of that damage."
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static EMBLEM: CardDef = card(
    "Ajani Steadfast Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::replacing(&Replacement::prevents_all_but(
            &DamageMatch {
                to: Some(Recipients::Both(
                    Players::You,
                    permanents(Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ])),
                )),
                ..DamageMatch::ANY
            },
            1,
        ))]),
    ],
);

pub static CARD: CardDef = Printed::AjaniSteadfast
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(
                        Keywords::FIRST_STRIKE
                            .union(Keywords::VIGILANCE)
                            .union(Keywords::LIFELINK),
                    ),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
            add_counters(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ]))),
                CounterKind::Loyalty,
                1,
            ),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::AndShared])])
    .card()
    .creating(&[&EMBLEM]);
