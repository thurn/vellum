//! Regressions for cards that once had no scenario at all, or whose definition the card table
//! refused: a target only a rare position has, a bonus for attacking or face-down creatures, and
//! protection from a class of source given to another permanent. Each fixture has the abilities
//! of the real card it is named for, which may have no file yet.

use vellum_card::prelude::*;
use vellum_card::{
    CardDef, Face, Protection, Recipients, SourceClass, Subject, Subtype, Subtypes, TargetKind,
    TriggerEvent,
};
use vellum_engine::CardTable;

use super::super::{Seen, killed_as, mutants, result};
use crate::CARDS;

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const YOURS: Filter = Filter::Whose(&Players::You);
const YOUR_ATTACKERS: Objects = permanents(Filter::All(&[CREATURE, YOURS, Filter::Attacking]));

const fn face(name: &'static str, types: Types, cost: &str) -> Face {
    Face::EMPTY.named(name).types(types).cost(mana(cost))
}

const fn protected_from(class: SourceClass) -> Modification {
    Modification::AddProtection(Protection::From(class))
}

/// Needs a Goblin card in its caster's graveyard.
static BOGGART_BIRTH_RITE: CardDef = face("Boggart Birth Rite", Types::SORCERY, "{B}")
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Subtype(Subtype::Goblin), YOURS]),
        ))
        .effect(&return_to_hand(target()))])
    .card();

/// Needs a spell that targets a permanent of its caster's.
static TURN_ASIDE: CardDef = face("Turn Aside", Types::INSTANT, "{U}")
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Targets {
                what: &Recipients::Permanents(permanents(YOURS)),
                only: false,
            },
        ))
        .effect(&counter(target()))])
    .card();

/// Has no mana cost, so that it is only ever spliced.
static EVERMIND: CardDef = Face::EMPTY
    .named("Evermind")
    .types(Types::INSTANT)
    .colors(Colors::BLUE)
    .subtypes(Subtypes::of(&[Subtype::Arcane]))
    .abilities(&[
        Ability::spell().effect(&draw(you(), 1)),
        Ability::splice_onto(
            &Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane)),
            mana("{1}{U}"),
        ),
    ])
    .card();

/// Needs two creatures blocking at once.
static DISSENSION_IN_THE_RANKS: CardDef =
    face("Dissension in the Ranks", Types::INSTANT, "{3}{R}{R}")
        .abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[CREATURE, Filter::Blocking]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[CREATURE, Filter::Blocking]),
                )
                .distinct(),
            ])
            .effect(&fight(target(), nth_target(1)))])
        .card();

/// Changes only creatures that are attacking, whoever controls them.
static MIGHTSTONE: CardDef = face("Mightstone", Types::ARTIFACT, "{4}")
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[CREATURE, Filter::Attacking])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();

/// Gives a keyword, which shows only once combat damage is dealt.
static BERSERKERS_ONSLAUGHT: CardDef =
    face("Berserkers' Onslaught", Types::ENCHANTMENT, "{3}{R}{R}")
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: YOUR_ATTACKERS,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        })])
        .card();

/// Changes only creatures that are face down.
static SECRET_PLANS: CardDef = face("Secret Plans", Types::ENCHANTMENT, "{G}{U}")
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[CREATURE, YOURS, Filter::FaceDown])),
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1)],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::TurnedFaceUp, Subject::A(YOURS)))
            .effect(&draw(you(), 1)),
    ])
    .card();

/// An Aura that gives protection from creatures.
static SPIRIT_MANTLE: CardDef = face("Spirit Mantle", Types::ENCHANTMENT, "{1}{W}")
    .subtypes(Subtypes::of(&[Subtype::Aura]))
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                protected_from(SourceClass::Creatures),
            ],
        }),
    ])
    .card();

/// A spell that gives protection from artifacts until end of turn.
static TEL_JILAD_DEFIANCE: CardDef = face("Tel-Jilad Defiance", Types::INSTANT, "{1}{G}")
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[protected_from(SourceClass::Artifacts)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();

static FIXTURES: &[&CardDef] = &[
    &BOGGART_BIRTH_RITE,
    &TURN_ASIDE,
    &EVERMIND,
    &DISSENSION_IN_THE_RANKS,
    &MIGHTSTONE,
    &BERSERKERS_ONSLAUGHT,
    &SECRET_PLANS,
    &SPIRIT_MANTLE,
    &TEL_JILAD_DEFIANCE,
];

/// Each fixture's generated scenarios all play, and tell every mutant of it from the card by
/// what the oracles compare.
#[test]
fn cards_once_without_a_playable_scenario_have_no_survivors() {
    assert_told_apart(FIXTURES);
}

/// Asserts that the generated scenarios of each of `fixtures` all play, and tell every mutant of
/// it from the card by what the oracles compare.
pub(super) fn assert_told_apart(fixtures: &'static [&'static CardDef]) {
    let cards: &'static CardTable = Box::leak(Box::new(CardTable::overriding(&CARDS, fixtures)));
    let mut wrong = Vec::new();
    for &def in fixtures {
        let generated = vellum_cards::derive::for_card_with(cards, def);
        wrong.extend((generated.failures.iter()).map(|f| format!("{}: {f}", def.name)));
        let mut baseline = Vec::new();
        for scenario in &generated.scenarios {
            match result(cards, scenario) {
                Ok(result) => baseline.push((scenario, result)),
                Err(e) => wrong.push(format!("{}: {}: {e:?}", def.name, scenario.name)),
            }
        }
        let mutants = mutants(def);
        assert!(!mutants.is_empty(), "{} has mutants", def.name);
        for m in mutants {
            if !killed_as(m.def, &baseline, Seen::ByOracles) {
                wrong.push(format!(
                    "{}: survived {}: {}",
                    def.name, m.node, m.neighbour
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
