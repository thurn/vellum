// Generated from the card store by `just card header`: notes go below the end marker.
//! Bilbo's Ring {3}
//! Legendary Artifact — Equipment
//!
//! During your turn, equipped creature has hexproof and can't be blocked.
//! Whenever equipped creature attacks alone, you draw a card and you lose 1 life.
//! Equip Halfling {1} ({1}: Attach to target Halfling you control. Equip only as a sorcery.)
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "Equip Halfling": a Halfling you control.
static HALFLING_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Halfling),
]))];

pub static CARD: CardDef = Printed::BilbosRing
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .only_if(&Condition::TurnOf(Players::You))
        .in_paragraph_before(),
        Ability::triggered(
            &const { Trigger::attacks_alone(vellum_card::Subject::AttachedTo, Players::You) },
        )
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::equip_quality(&HALFLING_YOU_CONTROL, mana("{1}")),
        Ability::equip(mana("{4}")),
    ])
    .wordings(&[Wording::of(2).says_you().joined(&[Join::And])])
    .card();
