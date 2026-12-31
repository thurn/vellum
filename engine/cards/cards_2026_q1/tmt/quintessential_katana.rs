// Generated from the card store by `just card header`: notes go below the end marker.
//! Quintessential Katana {W}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has "Whenever this creature deals combat damage, untap it and
//! you gain 2 life."
//! Whenever a Ninja you control enters, you may attach this Equipment to it.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Ninja),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::QuintessentialKatana
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &attach(this(), that_card()))),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::And])
            .refers(&[(2, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .grants(&[Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE)
        .effect(&sequence(&[Effect::Untap(this()), gain_life(you(), 2)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KATANA: &str = Card::QuintessentialKatana;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Quintessential Katana's holder untaps and you gain 2 life on damage")
            .battlefield(P0, &[KATANA, Prop::Vanilla, Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(KATANA, 2),
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.life(17),
                ME.life(22),
                ME.tapped(Prop::Vanilla, 0),
            ]),
        Scenario::new("Quintessential Katana untaps its bearer after damage to Wall of Wood")
            .interaction(&[Card::WallOfWood])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::QuintessentialKatana,
                    Card::Plains,
                    Card::Plains,
                    "Grizzly Bears",
                ],
            )
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &["Wall of Wood"])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, Card::QuintessentialKatana, 2),
                Action::choose(P0, DecisionKind::Attacker, "Grizzly Bears"),
                Action::choose(P1, DecisionKind::Blocker, "Wall of Wood"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Wall of Wood"),
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Grizzly Bears",
                    count: 0,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
            ]),
    ];
}
