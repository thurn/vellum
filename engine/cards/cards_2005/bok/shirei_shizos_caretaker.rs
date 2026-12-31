// Generated from the card store by `just card header`: notes go below the end marker.
//! Shirei, Shizo's Caretaker {4}{B}
//! Legendary Creature — Spirit, 2/2
//!
//! Whenever a creature with power 1 or less is put into your graveyard from the battlefield, you
//! may return that card to the battlefield at the beginning of the next end step if Shirei is still
//! on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL_CREATURE_OF_YOURS_DIES: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::BATTLEFIELD,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        power_at_most(1),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::ShireiShizosCaretaker
    .abilities(&[
        Ability::triggered(&SMALL_CREATURE_OF_YOURS_DIES).effect(&delay_with(1, that_card())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &if_then(
                Condition::OnBattlefield(this()),
                &may(you(), &return_to_battlefield(carried_object())),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A small creature that dies returns at the next end step")
                .battlefield(P0, &[Card::ShireiShizosCaretaker, Card::LlanowarElves])
                .interaction(&[Card::LightningBolt, Card::LlanowarElves])
                .hand(P1, &[Card::LightningBolt])
                .battlefield(P1, &[Card::Mountain])
                .actions(&[
                    THEM.casts(Card::LightningBolt),
                    THEM.chooses(DecisionKind::Target, Card::LlanowarElves),
                    Resolve,
                    ME.controls(Card::LlanowarElves, 0),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.yes(),
                    ME.controls(Card::LlanowarElves, 1),
                ]),
        ];
}
