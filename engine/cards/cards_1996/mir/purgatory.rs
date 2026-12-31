// Generated from the card store by `just card header`: notes go below the end marker.
//! Purgatory {2}{W}{B}
//! Enchantment
//!
//! Whenever a nontoken creature is put into your graveyard from the battlefield, exile that card.
//! At the beginning of your upkeep, you may pay {4} and 2 life. If you do, return a card exiled
//! with this enchantment to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::Purgatory
    .abilities(&[
        Ability::triggered(&DIES).effect(&exile_linked(Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(mana("{4}"), &[CostPart::Life(2)])),
            if_then(
                Condition::Did,
                &sequence(&[
                    choose(
                        you(),
                        exiled_with_this(),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    put_onto_battlefield(&PutOnto {
                        objects: those(),
                        under: Some(you()),
                        tapped: false,
                        linked: false,
                        attacking: None,
                        counters: &[],
                        changed: &[],
                        attacking_if: None,
                        counters_if: None,
                    }),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
