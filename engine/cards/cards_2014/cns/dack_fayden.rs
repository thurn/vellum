// Generated from the card store by `just card header`: notes go below the end marker.
//! Dack Fayden {1}{U}{R}
//! Legendary Planeswalker — Dack, loyalty 3
//!
//! +1: Target player draws two cards, then discards two cards.
//! −2: Gain control of target artifact.
//! −6: You get an emblem with "Whenever you cast a spell that targets one or more permanents, gain
//! control of those permanents."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static EMBLEM: CardDef = card(
    "Dack Fayden Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Targets {
            what: &Recipients::Permanents(permanents(Filter::Any)),
            only: false,
        },
    ))
    .effect(&modify(
        Objects::Carried,
        &[Modification::Control],
        Duration::Indefinite,
    ))])],
);

pub static CARD: CardDef = Printed::DackFayden
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 2),
                discard(target_player(), 2),
            ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DACK: &str = Card::DackFayden;
    const GROWTH: &str = Card::GiantGrowth;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("with the emblem, a spell takes control of the creature it targets")
                .interaction(&[GROWTH])
                .permanents(
                    P0,
                    &[Permanent::new(DACK).counters(CounterKind::Loyalty, 6)],
                )
                .battlefield(P0, &[Card::Forest])
                .hand(P0, &[GROWTH])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.activates(DACK, 2),
                    Resolve,
                    ME.casts(GROWTH),
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                ]),
        ];
}
