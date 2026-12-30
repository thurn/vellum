// Generated from the card store by `just card header`: notes go below the end marker.
//! Kadena, Slinking Sorcerer {1}{B}{G}{U}
//! Legendary Creature — Snake Wizard Sorcerer, 3/3
//!
//! The first face-down creature spell you cast each turn costs {3} less to cast.
//! Whenever a face-down creature you control enters, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_FACE_DOWN: RuleChange = RuleChange::nth_spell_costs(
    1,
    Players::You,
    Filter::All(&[Filter::FaceDown, Filter::Types(Types::CREATURE)]),
    SpellCost::Less(3),
);

const FACE_DOWN_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::FaceDown,
    ])),
);

pub static CARD: CardDef = Printed::KadenaSlinkingSorcerer
    .abilities(&[
        Ability::rule_change(&FIRST_FACE_DOWN),
        Ability::triggered(&FACE_DOWN_ENTERS).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KADENA: &str = Card::KadenaSlinkingSorcerer;
    const BENDER: &str = Card::Willbender;
    const TRACKER: &str = Card::AinokTracker;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Kadena casts the first face-down creature for nothing and draws")
            .interaction(&[BENDER])
            .battlefield(P0, &[KADENA])
            .hand(P0, &[BENDER])
            .actions(&[
                ME.casts_face(BENDER, FaceIx::DOWN),
                Resolve,
                ME.face_down(BENDER, 1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("A face-down spell cast before Kadena entered used her discount")
            .interaction(&[BENDER, TRACKER])
            .battlefield(
                P0,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[BENDER, KADENA, TRACKER])
            .actions(&[
                ME.casts_face(BENDER, FaceIx::DOWN),
                Resolve,
                ME.casts(KADENA),
                Resolve,
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: TRACKER,
                    available: false,
                }),
            ]),
    ];
}
