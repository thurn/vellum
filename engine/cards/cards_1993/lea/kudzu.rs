// Generated from the card store by `just card header`: notes go below the end marker.
//! Kudzu {1}{G}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! When enchanted land becomes tapped, destroy it. That land's controller may attach this Aura to a
//! land of their choice.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Kudzu
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&sequence(&[
                destroy(Objects::TriggeredOn),
                // An Aura that has left moves nowhere, so nobody is asked.
                if_then(
                    exists(&this()),
                    &sequence(&[
                        may_choose(
                            controller_of(Objects::TriggeredOn),
                            permanents(Filter::All(&[
                                Filter::Types(Types::LAND),
                                Filter::EnchantableByAll(&Objects::This),
                            ])),
                            Prompt::new(Purpose::Choose).most(1),
                        ),
                        attach(this(), those()),
                    ]),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Land)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the destroyed land's controller moves Kudzu to another land")
                .interaction(&[Card::Taiga])
                .battlefield(P0, &[Card::Taiga, Card::Taiga, Card::Taiga])
                .battlefield(P1, &[Card::Forest, Card::Island])
                .hand(P0, &[Card::Kudzu])
                .hand(P1, &[Prop::GreenCreature])
                .library(P1, &[Card::Swamp])
                .actions(&[
                    ME.casts(Card::Kudzu),
                    ME.targets(Card::Forest),
                    Resolve,
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.casts(Prop::GreenCreature),
                    Resolve,
                    THEM.yes(),
                    THEM.picks(Card::Island),
                    THEM.has(Zone::Graveyard, Card::Forest, 1),
                    ME.controls(Card::Kudzu, 1),
                ]),
        ];
}
