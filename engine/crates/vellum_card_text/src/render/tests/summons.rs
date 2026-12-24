//! A Saga that is a creature: its chapters, flavor words and keywords, as the Summons and the
//! Dominants' back faces print them.

use super::{one_face, render, render_ability};
use crate::counter::CounterKind;
use crate::definition::FlavorWord;
use crate::effect::build::{
    add_counters_up_to, draw, enters_with_additional, exile, permanents, prevent_all_damage,
    return_to_battlefield, return_transformed_with, sequence, target, this, those, you,
};
use crate::prelude::{Ability, CardDef, Face, Types};
use crate::trigger::{CastNumber, Trigger};
use crate::{Amount, Effect, Filter, Keywords, Objects, Players, Subtype, Subtypes, TargetSpec};

const SAGA_CREATURE: Face = Face::EMPTY
    .types(Types::ENCHANTMENT.union(Types::CREATURE))
    .subtypes(Subtypes::of(&[Subtype::Saga]))
    .power_toughness(4, 5);

const OPPOSING: Filter = Filter::Whose(&Players::EachOpponent);
const TAPPED: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Tapped,
    OPPOSING,
]));

/// Summon: Shiva's "III — Diamond Dust — Draw a card ...": the chapter symbols come first.
#[test]
fn a_chapters_flavor_word_follows_its_symbols() {
    static CARD: CardDef = one_face(
        "Test Summon",
        &[SAGA_CREATURE
            .abilities(&[Ability::chapters::<1, 2>().effect(&draw(you(), 1))])
            .flavor_words(&[FlavorWord::new(0, "Heavenly Strike")])],
    );
    assert_eq!(render(&CARD), "I, II — Heavenly Strike — Draw a card.");
}

/// Summon: Bahamut's "Flying" is its last paragraph.
#[test]
fn a_saga_creatures_keywords_follow_its_chapters() {
    static CARD: CardDef = one_face(
        "Test Summon",
        &[SAGA_CREATURE
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::chapter(1).effect(&draw(you(), 1))])],
    );
    assert_eq!(render(&CARD), "I — Draw a card.\nFlying");
}

/// Summon: Shiva's count of "tapped creature your opponents control".
#[test]
fn a_count_of_every_opponents_permanents_says_your_opponents() {
    static CARD: CardDef = one_face(
        "Test Summon",
        &[
            SAGA_CREATURE.abilities(&[Ability::chapter(3).effect(&Effect::Draw {
                player: you(),
                count: Amount::Count(&TAPPED),
            })]),
        ],
    );
    assert_eq!(
        render(&CARD),
        "III — Draw a card for each tapped creature your opponents control."
    );
}

/// Shiva, Warden of Ice's last chapter: no "Sacrifice after" line, and no controller for the
/// card that returns.
#[test]
fn a_chapter_that_returns_its_saga_names_no_controller() {
    static CHAPTER: Effect = sequence(&[
        Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            OPPOSING,
        ]))),
        exile(this()),
        return_to_battlefield(those()),
    ]);
    static CARD: CardDef = one_face(
        "Test Summon",
        &[SAGA_CREATURE.abilities(&[Ability::chapter(3).effect(&CHAPTER)])],
    );
    assert_eq!(
        render(&CARD),
        "III — Tap all lands your opponents control. Exile this Saga, then return it to the \
         battlefield."
    );
}

/// "Put up to three lore counters on it" (Esper Terra).
#[test]
fn an_optional_number_of_counters_says_up_to() {
    static PUT: Effect = add_counters_up_to(target(), CounterKind::Lore, 3);
    static CHAPTER: Ability = Ability::chapter(1)
        .target(&TargetSpec::creature())
        .effect(&PUT);
    static CARD: CardDef = one_face("Test Summon", &[SAGA_CREATURE.abilities(&[CHAPTER])]);
    assert_eq!(
        render(&CARD),
        "I — Put up to three lore counters on target creature."
    );
}

/// "Put it onto the battlefield transformed ... with a finality counter on it" (Esper Origins).
#[test]
fn a_card_put_onto_the_battlefield_transformed_names_its_counters() {
    static BACK: Effect = sequence(&[
        exile(this()),
        return_transformed_with(those(), CounterKind::Finality, 1),
    ]);
    static CARD: CardDef = one_face(
        "Test Summon",
        &[SAGA_CREATURE.abilities(&[Ability::chapter(1).effect(&BACK)])],
    );
    let text = render(&CARD);
    assert!(
        text.contains(
            "onto the battlefield transformed under its owner's control with a finality counter \
             on it"
        ),
        "{text}"
    );
}

/// Torgal's trigger: "your first Human creature spell each turn", and what it does to the spell.
#[test]
fn a_cast_numbered_by_its_filter_names_the_kind_of_spell() {
    static FIRST: Trigger = Trigger::casts(
        Players::You,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Human),
        ]),
    )
    .numbered(CastNumber::ByCasterMatching(1));
    static COUNTER: Effect =
        enters_with_additional(Objects::TriggeredOn, CounterKind::PlusOne, Amount::Fixed(1));
    let text = render_ability(&Ability::triggered(&FIRST).effect(&COUNTER));
    assert!(
        text.starts_with("Whenever you cast your first Human creature spell each turn, "),
        "{text}"
    );
    assert!(
        text.contains("enters with an additional +1/+1 counter on it"),
        "{text}"
    );
}

/// Summon: Alexander's "prevent all damage that would be dealt to creatures you control".
#[test]
fn a_prevention_for_permanents_names_them() {
    const YOURS: Objects = permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]));
    static CARD: CardDef = one_face(
        "Test Summon",
        &[SAGA_CREATURE.abilities(&[Ability::chapter(1).effect(&prevent_all_damage(YOURS))])],
    );
    assert_eq!(
        render(&CARD),
        "I — Prevent all damage that would be dealt to all creatures you control this turn."
    );
}
