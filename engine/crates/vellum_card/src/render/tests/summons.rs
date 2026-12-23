//! A Saga that is a creature: its chapters, flavor words and keywords, as the Summons and the
//! Dominants' back faces print them.

use super::{one_face, render};
use crate::definition::FlavorWord;
use crate::effect::build::{
    draw, exile, permanents, return_to_battlefield, sequence, this, those, you,
};
use crate::prelude::{Ability, CardDef, Face, Types};
use crate::{Amount, Effect, Filter, Keywords, Objects, Players, Subtype, Subtypes};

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
