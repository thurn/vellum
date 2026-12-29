//! Attack triggers that count the creatures declared: battalion, "whenever equipped creature and
//! at least one other creature attack", "whenever you attack with three or more creatures" and
//! "whenever two or more creatures attack".

use crate::definition::{CardDef, Face, card};
use crate::effect::build::{creature, draw, gain_life};
use crate::effect::{Effect, Players};
use crate::phrases::battalion;
use crate::render::render;
use crate::trigger::{Declared, Subject, Trigger};
use crate::{Ability, Subtype, Subtypes, Types};

static GAIN: Effect = gain_life(Players::You, 1);
static DRAW: Effect = draw(Players::You, 1);

static ELITE: CardDef = card(
    "Test Elite",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[battalion(&GAIN)],
        ..Face::EMPTY
    }],
);

static EQUIPPED_AND_ONE: Trigger =
    Trigger::attacks_with(Subject::AttachedTo, Declared::at_least(2), Players::You);
static LENS: CardDef = card(
    "Test Lens",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::triggered(&EQUIPPED_AND_ONE).effect(&DRAW)],
        ..Face::EMPTY
    }
    .subtypes(Subtypes::of(&[Subtype::Equipment]))],
);

static THREE: Trigger = Trigger::attack_with(Players::You, creature(), Declared::at_least(3));
static TWO_ANY: Trigger =
    Trigger::attack_with(Players::EachPlayer, creature(), Declared::at_least(2));
static AT_PLANESWALKERS: Trigger = Trigger::attacks_your_planeswalkers(Players::EachOpponent);
static AT_EACH_PLANESWALKER: Trigger =
    Trigger::attacks_each_of_your_planeswalkers(Players::EachOpponent);
static OATH: CardDef = card(
    "Test Oath",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&AT_EACH_PLANESWALKER).effect(&GAIN)],
        ..Face::EMPTY
    }],
);
static COMPANION: CardDef = card(
    "Test Companion",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&AT_PLANESWALKERS).effect(&GAIN)],
        ..Face::EMPTY
    }],
);
static GUIDE: CardDef = card(
    "Test Guide",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&THREE).effect(&GAIN),
            Ability::triggered(&TWO_ANY).effect(&GAIN),
        ],
        ..Face::EMPTY
    }],
);

static ATTACKED: Trigger = Trigger::your_opponents_are_attacked();
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&ATTACKED).effect(&GAIN)],
        ..Face::EMPTY
    }],
);

#[test]
fn your_opponents_are_attacked() {
    assert_eq!(
        render(&WATCHER),
        "Whenever one or more of your opponents are attacked, you gain 1 life."
    );
}

#[test]
fn battalion_is_an_ability_word_on_this_creature_and_two_others() {
    assert_eq!(
        render(&ELITE),
        "Battalion — Whenever this creature and at least two other creatures attack, you gain 1 life."
    );
}

#[test]
fn equipped_creature_and_one_other_creature_attack() {
    assert_eq!(
        render(&LENS),
        "Whenever equipped creature and at least one other creature attack, draw a card."
    );
}

#[test]
fn a_count_of_a_players_attackers() {
    assert_eq!(
        render(&GUIDE),
        "Whenever you attack with three or more creatures, you gain 1 life.\n\
         Whenever two or more creatures attack, you gain 1 life."
    );
}

#[test]
fn an_opponent_attacks_planeswalkers_of_yours() {
    assert_eq!(
        render(&COMPANION),
        "Whenever an opponent attacks one or more planeswalkers you control, you gain 1 life."
    );
    assert_eq!(
        render(&OATH),
        "Whenever an opponent attacks a planeswalker you control with one or more creatures, you \
         gain 1 life."
    );
}

static OPPONENT_ATTACKS_YOU: Trigger = Trigger::attack_with(
    Players::EachOpponent,
    crate::Filter::Any,
    Declared::ANY.at_you(),
);
static OPPONENTS_TWO: Trigger = Trigger::attack_with(
    Players::EachOpponent,
    creature(),
    Declared::at_least(2).at_you(),
);
static YOU_ATTACK_A_PLAYER: Trigger =
    Trigger::attack_with(Players::You, crate::Filter::Any, Declared::ANY.at_player());
static BLOCKED_BY_THREE: Trigger = Trigger::becomes_blocked_by_at_least(Subject::This, 3);
static SENTRY: CardDef = card(
    "Test Sentry",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&OPPONENT_ATTACKS_YOU).effect(&GAIN),
            Ability::triggered(&OPPONENTS_TWO).effect(&GAIN),
            Ability::triggered(&YOU_ATTACK_A_PLAYER).effect(&GAIN),
            Ability::triggered(&BLOCKED_BY_THREE).effect(&GAIN),
        ],
        ..Face::EMPTY
    }],
);

#[test]
fn an_attack_on_a_player_says_how_many_only_where_it_counts() {
    assert_eq!(
        render(&SENTRY),
        "Whenever an opponent attacks you, you gain 1 life.\n\
         Whenever an opponent attacks you with two or more creatures, you gain 1 life.\n\
         Whenever you attack a player, you gain 1 life.\n\
         Whenever this creature becomes blocked by three or more creatures, you gain 1 life."
    );
}

static ZOMBIES: crate::Filter = crate::Filter::Subtype(crate::Subtype::Zombie);
static WITH_A_ZOMBIE: Trigger =
    Trigger::attacks_with_at_least(Subject::This, 1, &ZOMBIES, Players::You);
static WITH_TWO_ZOMBIES: Trigger =
    Trigger::attacks_with_at_least(Subject::This, 2, &ZOMBIES, Players::You);
static HERDER: CardDef = card(
    "Test Herder",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::triggered(&WITH_A_ZOMBIE).effect(&GAIN),
            Ability::triggered(&WITH_TWO_ZOMBIES).effect(&GAIN),
        ],
        ..Face::EMPTY
    }],
);

#[test]
fn an_attack_beside_creatures_of_a_kind_counts_them_without_other() {
    assert_eq!(
        render(&HERDER),
        "Whenever this creature and at least one Zombie attack, you gain 1 life.\n\
         Whenever this creature and at least two Zombies attack, you gain 1 life."
    );
}
