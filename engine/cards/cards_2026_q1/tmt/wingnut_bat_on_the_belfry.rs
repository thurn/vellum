// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingnut, Bat on the Belfry {1}{R}
//! Legendary Creature — Bat Mutant, 1/2
//!
//! Alliance — Whenever another creature you control enters, Wingnut gains your choice of flying,
//! menace, or haste until end of turn.
//! Whenever Wingnut attacks, each other attacking creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const ALLIANCE: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WingnutBatOnTheBelfry
    .abilities(&[
        Ability::triggered(&ALLIANCE).effect(&modify_by_choice(
            this(),
            &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddKeywords(Keywords::MENACE),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
        whenever_attacks(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WINGNUT: &str = Card::WingnutBatOnTheBelfry;

    const ALLIANCE_BOARD: Scenario = Scenario::new("")
        .hand(P0, &[Prop::Vanilla])
        .battlefield(P0, &[Card::Island, Card::Island, WINGNUT])
        .battlefield(P1, &[Prop::Vanilla]);

    pub const SCENARIOS: &[Scenario] = &[
        ALLIANCE_BOARD
            .titled("Wingnut gains flying and attacks over a creature without it")
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.chooses_number(8),
                ME.attacks_with(WINGNUT),
                Resolve,
                advance_to(1, TurnStep::End),
                THEM.life(19),
            ]),
        ALLIANCE_BOARD
            .titled("Wingnut gains menace and one creature cannot block it")
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.chooses_number(22),
                ME.attacks_with(WINGNUT),
                Resolve,
                advance_to(1, TurnStep::End),
                THEM.life(19),
            ]),
        Scenario::new("Wingnut gains haste and attacks the turn it enters")
            .hand(P0, &[WINGNUT, Prop::Vanilla])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Island, Card::Island],
            )
            .actions(&[
                ME.casts(WINGNUT),
                Resolve,
                ME.casts(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.chooses_number(2),
                ME.attacks_with(WINGNUT),
                Resolve,
                advance_to(1, TurnStep::End),
                THEM.life(19),
            ]),
    ];
}
