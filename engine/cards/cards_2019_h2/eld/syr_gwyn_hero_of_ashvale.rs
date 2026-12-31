// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Gwyn, Hero of Ashvale {3}{R}{W}{B}
//! Legendary Creature — Human Knight, 5/5
//!
//! Vigilance, menace
//! Whenever an equipped creature you control attacks, you draw a card and you lose 1 life.
//! Equipment you control have equip Knight {0}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Equipped,
    ])),
);

/// "Equip Knight": a Knight you control.
static KNIGHT_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Knight),
]))];

pub static CARD: CardDef = Printed::SyrGwynHeroOfAshvale
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::equip_quality(&KNIGHT_YOU_CONTROL, mana("{0}"))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Leonin Shikari lets Syr Gwyn equip Behemoth Sledge at instant speed")
                .interaction(&[Card::BehemothSledge, Card::LeoninShikari])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::BehemothSledge,
                        Card::LeoninShikari,
                        Card::LeoninShikari,
                        Card::SyrGwynHeroOfAshvale,
                    ],
                )
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::activate_granted(P0, Card::BehemothSledge, 0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::SyrGwynHeroOfAshvale,
                        token: false,
                        power: 7,
                        toughness: 7,
                    }),
                ]),
        ];
}
