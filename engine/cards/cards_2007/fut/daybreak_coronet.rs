// Generated from the card store by `just card header`: notes go below the end marker.
//! Daybreak Coronet {W}{W}
//! Enchantment — Aura
//!
//! Enchant creature with another Aura attached to it
//! Enchanted creature gets +3/+3 and has first strike, vigilance, and lifelink. (Damage dealt by
//! the creature also causes its controller to gain that much life.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaybreakCoronet
    .abilities(&[
        Ability::spell().target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnchantedByAnother]),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(
                    Keywords::FIRST_STRIKE
                        .union(Keywords::VIGILANCE)
                        .union(Keywords::LIFELINK),
                ),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("daybreak coronet fizzles when the other aura is destroyed in response")
                .interaction(&["Silvercoat Lion", "Holy Strength", "Demystify"])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &["Plains", "Plains", "Plains", "Silvercoat Lion"])
                .hand(P0, &["Holy Strength", "Daybreak Coronet"])
                .library(P0, &["Island"; 20])
                .battlefield(P1, &["Plains"])
                .hand(P1, &["Demystify"])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Holy Strength"),
                    Action::cast(P0, "Daybreak Coronet"),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, "Demystify"),
                    Action::choose(P1, DecisionKind::Target, "Holy Strength"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Holy Strength"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some("Demystify"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: "Daybreak Coronet",
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Daybreak Coronet"),
                        count: 1,
                    }),
                ]),
        ];
}
