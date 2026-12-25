// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechtitan Core {2}
//! Artifact — Vehicle, 2/4
//!
//! {5}, Exile this Vehicle and four other artifact creatures and/or Vehicles you control: Create
//! Mechtitan, a legendary 10/10 Construct artifact creature token with flying, vigilance, trample,
//! lifelink, and haste that's all colors. When that token leaves the battlefield, return all cards
//! exiled with this Vehicle except this card to the battlefield tapped under their owners' control.
//! Crew 2
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MECHTITAN: CardDef = Token::Mechtitan
    .keywords(
        Keywords::FLYING
            .union(Keywords::VIGILANCE)
            .union(Keywords::TRAMPLE)
            .union(Keywords::LIFELINK)
            .union(Keywords::HASTE),
    )
    .card();

const ARTIFACT_CREATURES_AND_VEHICLES: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
    Filter::Subtype(Subtype::Vehicle),
]);

const RETURN_THE_OTHERS: PutOnto = PutOnto {
    tapped: true,
    ..onto_battlefield(exiled_with_this())
};

pub static CARD: CardDef = Printed::MechtitanCore
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{5}"),
            &[
                CostPart::EXILE,
                CostPart::exile_other(4, Zone::Battlefield, ARTIFACT_CREATURES_AND_VEHICLES),
            ],
        ))
        .effect(&sequence(&[
            create_tokens(you(), &MECHTITAN, 1),
            delay_with(1, those()),
        ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Leaves,
                vellum_card::Subject::Carried(Filter::Any),
            )
            .next(),
        )
        .effect(&put_onto_battlefield(&RETURN_THE_OTHERS)),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&MECHTITAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CORE: &str = Card::MechtitanCore;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The four other permanents return tapped when Mechtitan leaves")
            .interaction(&[Card::Unsummon, Card::SmugglersCopter, Card::SkySkiff])
            .hand(P0, &[Card::Unsummon])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    CORE,
                    Card::Ornithopter,
                    Card::Memnite,
                    Card::PhyrexianWalker,
                    Card::SmugglersCopter,
                    Card::SkySkiff,
                ],
            )
            .actions(&[
                ME.activates(CORE, 0),
                ME.picks(Card::Ornithopter),
                ME.picks(Card::Memnite),
                ME.picks(Card::PhyrexianWalker),
                ME.picks(Card::SmugglersCopter),
                ME.has(Zone::Exile, CORE, 1),
                ME.controls(Card::SkySkiff, 1),
                Resolve,
                ME.controls("Mechtitan", 1),
                ME.token_pt("Mechtitan", 10, 10),
                ME.casts(Card::Unsummon),
                Resolve,
                Resolve,
                ME.controls("Mechtitan", 0),
                ME.has(Zone::Exile, CORE, 1),
                ME.controls(Card::Ornithopter, 1),
                ME.tapped(Card::Ornithopter, 1),
                ME.tapped(Card::Memnite, 1),
                ME.tapped(Card::PhyrexianWalker, 1),
                ME.tapped(Card::SmugglersCopter, 1),
                ME.tapped(Card::SkySkiff, 0),
            ]),
        Scenario::new("Mechtitan Core can't be activated with only three others")
            .interaction(&[Card::Unsummon])
            .hand(P0, &[Card::Unsummon])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    CORE,
                    Card::Ornithopter,
                    Card::Memnite,
                    Card::PhyrexianWalker,
                    Prop::Artifact,
                ],
            )
            .actions(&[ME.can_activate(CORE, false)]),
        Scenario::new("A token exiled for Mechtitan Core does not return")
            .interaction(&[Card::Unsummon, Card::ServoExhibition])
            .hand(P0, &[Card::ServoExhibition, Card::Unsummon])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Plains,
                    Card::Plains,
                    CORE,
                    Card::Ornithopter,
                    Card::Memnite,
                    Card::PhyrexianWalker,
                ],
            )
            .actions(&[
                ME.casts(Card::ServoExhibition),
                Resolve,
                ME.activates(CORE, 0),
                ME.picks("Servo Token"),
                ME.picks("Servo Token"),
                ME.picks(Card::Ornithopter),
                ME.picks(Card::Memnite),
                Resolve,
                ME.casts(Card::Unsummon),
                ME.targets("Mechtitan"),
                Resolve,
                Resolve,
                ME.controls("Servo Token", 0),
                ME.tapped(Card::Ornithopter, 1),
                ME.tapped(Card::Memnite, 1),
                ME.tapped(Card::PhyrexianWalker, 0),
            ]),
        Scenario::new("A stolen permanent exiled for Mechtitan Core returns to its owner")
            .interaction(&[
                Card::Unsummon,
                Card::ControlMagic,
                Card::SmugglersCopter,
                Card::SkySkiff,
            ])
            .hand(P0, &[Card::ControlMagic, Card::Unsummon])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    CORE,
                    Card::Memnite,
                    Card::PhyrexianWalker,
                    Card::SmugglersCopter,
                    Card::SkySkiff,
                ],
            )
            .battlefield(P1, &[Card::Ornithopter])
            .actions(&[
                ME.casts(Card::ControlMagic),
                ME.targets(Card::Ornithopter),
                Resolve,
                ME.activates(CORE, 0),
                ME.picks(Card::Ornithopter),
                ME.picks(Card::Memnite),
                ME.picks(Card::PhyrexianWalker),
                ME.picks(Card::SmugglersCopter),
                Resolve,
                ME.casts(Card::Unsummon),
                Resolve,
                Resolve,
                THEM.controls(Card::Ornithopter, 1),
                THEM.tapped(Card::Ornithopter, 1),
                ME.controls(Card::Ornithopter, 0),
                ME.controls(Card::Memnite, 1),
            ]),
    ];
}
