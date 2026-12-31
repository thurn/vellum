// Generated from the card store by `just card header`: notes go below the end marker.
//! Malakir Rebirth {B}
//! Instant
//!
//! Choose target creature. You lose 2 life. Until end of turn, that creature gains "When this
//! creature dies, return it to the battlefield tapped under its owner's control."
//!
//! Malakir Mire
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::PutOnto;

pub static CARD: CardDef = card_with_shape(
    Card::MalakirRebirth,
    PrintedShape::MalakirRebirth,
    &[
        Printed::MalakirRebirth
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    lose_life(you(), 2),
                    modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
                ]))])
            .grants(&[
                Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(Objects::TriggeredOnIn(Zone::Graveyard))
                })),
            ]),
        Printed::MalakirMire.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("test-single-malakirrebirth")
        .titled("a creature given Malakir Rebirth returns after Lightning Bolt destroys it")
        .interaction(&["Lightning Bolt"])
        .seed(0)
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &["Swamp", "Balduvian Bears", "Mountain"])
        .hand(P0, &["Malakir Rebirth", "Lightning Bolt"])
        .library(P0, &["Island"; 20])
        .library(P1, &["Island"; 20])
        .actions(&[
            Action::pass(P0),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::cast(P0, "Malakir Rebirth"),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Balduvian Bears",
                count: 1,
            }),
            Action::cast(P0, "Lightning Bolt"),
            Action::choose(P0, DecisionKind::Target, "Balduvian Bears"),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Balduvian Bears",
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Graveyard,
                card: Some("Lightning Bolt"),
                count: 1,
            }),
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
        ])];
}
