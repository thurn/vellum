//! The wording of the ability stickers of Unfinity's sheets that count generic mana, the words of a
//! type line and creature types, or compare sizes and mana values.

use crate::prelude::*;
use crate::render::render;
use crate::{Face, FlavorWord, SharedQuality, Zone};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

/// The text of a creature that has `ability`, after an ability word if it has one.
fn on_a_creature(ability: &'static Ability, word: &'static [FlavorWord]) -> String {
    let face = Face::EMPTY
        .types(Types::CREATURE)
        .abilities(std::slice::from_ref(ability))
        .flavor_words(word);
    render(&card("Test Creature", Box::leak(Box::new([face]))))
}

#[test]
fn triggers_that_count_generic_mana_type_words_and_sizes_render_as_their_slots() {
    const GENERIC: Amount = Amount::GenericInCost(Objects::TriggeredOn);
    const WORDS: Amount = Amount::TypeWordCount(Objects::This);
    static SIZES: &[SharedQuality] = &[SharedQuality::Power, SharedQuality::Toughness];
    static CASES: [(Ability, &str); 3] = [
        // Sheet 5.
        (
            Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&modify(
                this(),
                &[Modification::plus_pt_by(&GENERIC, &GENERIC)],
                Duration::EndOfTurn,
            )),
            "Whenever you cast a spell, this creature gets +X/+X until end of turn, where X is the \
             amount of generic mana in that spell's mana cost.",
        ),
        // Sheet 38.
        (
            whenever_attacks(&modify(
                this(),
                &[Modification::plus_pt_by(&WORDS, &Amount::Fixed(0))],
                Duration::EndOfTurn,
            ))
            .only_if(&Condition::Is(
                Objects::This,
                Filter::Not(&Filter::Subtype(Subtype::Brushwagg)),
            )),
            "Whenever this creature attacks, if it's not a Brushwagg, it gets +X/+0 until end of \
             turn, where X is the number of supertypes, card types, and subtypes it has.",
        ),
        // Sheet 39.
        (
            whenever_attacks(&Effect::Tap(permanents(Filter::All(&[
                CREATURE,
                Filter::Whose(&Players::EachOpponent),
                Filter::SharesOneOf(&SIZES, &Objects::This),
            ])))),
            "Whenever this creature attacks, tap each creature an opponent controls with the same \
             power and/or same toughness as this creature.",
        ),
    ];
    for (ability, words) in &CASES {
        assert_eq!(on_a_creature(ability, &[]), *words);
    }
}

#[test]
fn protection_from_mana_value_parity_types_and_permanents_renders_as_its_slot() {
    macro_rules! protection {
        ($condition:expr, $from:expr) => {
            Ability::static_ability(&LayerSpec {
                affected: this(),
                condition: $condition,
                modifications: &[Modification::AddProtection(Protection::From(&$from))],
            })
        };
    }
    const ARTIFACTS: Condition = Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(3),
    );
    static METALCRAFT: &[FlavorWord] = &[FlavorWord::new(0, "Metalcraft")];
    static CASES: [(Ability, &str); 4] = [
        // Sheet 27.
        (
            protection!(None, mana_value_odd()),
            "Protection from odd mana values",
        ),
        // Sheet 40, which prints the condition last.
        (
            protection!(
                Some(ARTIFACTS),
                Filter::All(&[Filter::InZone(Zone::Battlefield), Filter::Not(&CREATURE)])
            ),
            "Metalcraft — As long as you control three or more artifacts, this creature has protection \
             from noncreature permanents.",
        ),
        // Sheet 41.
        (
            protection!(
                None,
                Filter::All(&[CREATURE, Filter::CreatureTypeCountAtLeast(2)])
            ),
            "Protection from creatures with two or more creature types",
        ),
        // Sheet 42.
        (
            protection!(None, mana_value_even()),
            "Protection from even mana values",
        ),
    ];
    for (ability, words) in &CASES {
        let word: &'static [FlavorWord] = if words.starts_with("Metalcraft") {
            METALCRAFT
        } else {
            &[]
        };
        assert_eq!(on_a_creature(ability, word), *words);
    }
}
