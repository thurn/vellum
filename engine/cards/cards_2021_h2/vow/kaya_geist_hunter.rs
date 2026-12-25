// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya, Geist Hunter {1}{W}{B}
//! Legendary Planeswalker — Kaya, loyalty 3
//!
//! +1: Creatures you control gain deathtouch until end of turn. Put a +1/+1 counter on up to one
//! target creature token you control.
//! −2: Until end of turn, if one or more tokens would be created under your control, twice that
//! many of those tokens are created instead.
//! −6: Exile all cards from all graveyards, then create a 1/1 white Spirit creature token with
//! flying for each card exiled this way.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Kaya, Geist Hunter
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::KayaGeistHunter
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Token,
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                    Duration::EndOfTurn,
                ),
                add_counters(target(), CounterKind::PlusOne, 1),
            ])),
        Ability::activated(Cost::loyalty(-2)).effect(&replace_until(
            &Replacement::tokens_created(Players::You, Rewrite::Multiply(2)),
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(-6)).effect(&sequence(&[
            exile(Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Any,
            }),
            create_tokens_arriving(you(), &SPIRIT, Amount::ThatMany, Arrival::NONE),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::BLOOD_TOKEN;

    const KAYA: &str = Card::KayaGeistHunter;
    const SERVITOR: &str = Card::BloodServitor;

    const PROCESSION: &str = Card::AnointedProcession;
    const QUINA: &str = Card::QuinaQuGourmet;
    const FROG: &str = "Frog Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Kaya, Geist Hunter's −2 doubles the Blood token Blood Servitor creates")
            .interaction(&[SERVITOR])
            .battlefield(P0, &[KAYA, Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[SERVITOR])
            .actions(&[
                ME.activates(KAYA, 1), // −2
                Resolve,
                ME.casts(SERVITOR),
                Resolve,
                Resolve,
                ME.controls(BLOOD_TOKEN, 2),
            ]),
        Scenario::new("Kaya's −2 and Anointed Procession each double the tokens once")
            .interaction(&[SERVITOR, PROCESSION])
            .battlefield(
                P0,
                &[KAYA, PROCESSION, Card::Forest, Card::Forest, Card::Forest],
            )
            .hand(P0, &[SERVITOR])
            .actions(&[
                ME.activates(KAYA, 1), // −2
                Resolve,
                ME.casts(SERVITOR),
                Resolve,
                Resolve,
                ME.controls(BLOOD_TOKEN, 4),
            ]),
        Scenario::new("Kaya's −2 also doubles the Frog that Quina adds first")
            .interaction(&[SERVITOR, QUINA])
            .battlefield(P0, &[KAYA, QUINA, Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[SERVITOR])
            .actions(&[
                ME.activates(KAYA, 1), // −2
                Resolve,
                ME.casts(SERVITOR),
                Resolve,
                Resolve,
                ME.picks(QUINA),
                ME.controls(BLOOD_TOKEN, 2),
                ME.controls(FROG, 2),
            ]),
    ];
}
