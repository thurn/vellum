// Generated from the card store by `just card header`: notes go below the end marker.
//! Elenda, the Dusk Rose {2}{W}{B}
//! Legendary Creature — Vampire Knight, 1/1
//!
//! Lifelink
//! Whenever another creature dies, put a +1/+1 counter on Elenda.
//! When Elenda dies, create X 1/1 white Vampire creature tokens with lifelink, where X is Elenda's
//! power.
// End of the generated card header.
// Provisional (unread eea6b6377d04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elenda, the Dusk Rose
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::ElendaTheDuskRose
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &VAMPIRE,
                Amount::Power(Objects::This),
                Arrival::NONE,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&VAMPIRE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Elenda gets a counter when Lightning Bolt kills another creature")
                .interaction(&[Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &["Plains", "Plains", "Swamp", "Swamp", "Mountain", "Mountain"],
                )
                .hand(P0, &["Lightning Bolt", "Elenda, the Dusk Rose"])
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Silvercoat Lion"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Elenda, the Dusk Rose"),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Lightning Bolt"),
                    Action::choose(P0, DecisionKind::Target, "Silvercoat Lion"),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Elenda, the Dusk Rose",
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Lightning Bolt"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Silvercoat Lion"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: "Elenda, the Dusk Rose",
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                ]),
        ];
}
