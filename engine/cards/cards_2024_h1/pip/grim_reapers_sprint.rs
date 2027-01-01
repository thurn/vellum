// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Reaper's Sprint {4}{R}
//! Enchantment — Aura
//!
//! Morbid — This spell costs {3} less to cast if a creature died this turn.
//! Enchant creature
//! When this Aura enters, untap each creature you control. If it's your main phase, there is an
//! additional combat phase after this phase.
//! Enchanted creature gets +2/+2 and has haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimReapersSprint
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(3),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&sequence(&[
            Effect::Untap(permanents(creature_you_control())),
            if_then(
                Condition::During {
                    turn: Some(Players::You),
                    point: TurnPoint::Phase(TurnPhase::Main),
                },
                &Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Main,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
