// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnath, Locus of Rage {3}{R}{R}{G}{G}
//! Legendary Creature — Elemental, 5/5
//!
//! Landfall — Whenever a land you control enters, create a 5/5 red and green Elemental creature
//! token.
//! Whenever Omnath or another Elemental you control dies, Omnath deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread 669a53bb643a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Omnath, Locus of Rage
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static ELEMENTAL: CardDef = Token::ElementalTokenRg.card();
const TRIGGER_2: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Elemental),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OmnathLocusOfRage
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&create_tokens(you(), &ELEMENTAL, 1)),
        Ability::triggered(&TRIGGER_2)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Omnath sees no Elemental die after Omnath has already died")
                .interaction(&[Card::BlastfireBolt, Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Omnath, Locus of Rage", "Lightning Elemental"])
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Mountain"; 7])
                .hand(P1, &["Blastfire Bolt", "Lightning Bolt"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P1, "Lightning Bolt"),
                    Action::choose(P1, DecisionKind::Target, "Lightning Elemental"),
                    Action::cast(P1, "Blastfire Bolt"),
                    Action::choose(P1, DecisionKind::Target, "Omnath, Locus of Rage"),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Lightning Bolt"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Blastfire Bolt"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Omnath, Locus of Rage"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Lightning Elemental"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 17,
                    }),
                ]),
        ];
}
