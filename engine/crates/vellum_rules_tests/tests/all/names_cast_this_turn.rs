//! Which names the game notes of the spells cast this turn
//! ([`Filter::SameNameAsSpellCastThisTurn`]): those of a spell that was cast, and not a name that
//! only a copy of it has ([CR 707.10]): "a copy of a spell isn't cast". And none in a game whose
//! cards don't ask.
//!
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710

use vellum_card::effect::build::{copy_spell_except, may_cast_on, target, you};
use vellum_card::{
    Ability, CardDef, CastTerms, Castings, CopyChange, CopyException, Cost, ExceptIx, Face, FaceIx,
    ObjectAbility, Objects, TargetKind, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::filter::Filter;
use crate::facade::state::{StackEntry, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

/// "You may cast a spell from your hand without paying its mana cost if it has the same name as a
/// spell that was cast this turn."
static READER: CardDef = vellum_card::card(
    "Test Name Reader",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::TAP).effect(&may_cast_on(
            you(),
            Objects::InZoneOf {
                zone: Zone::Hand,
                players: &you(),
                filter: Filter::Any,
            },
            &CastTerms::FREE.spells(&Filter::SameNameAsSpellCastThisTurn),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An instant for {0} that does nothing.
static NOTHING: CardDef = vellum_card::card(
    "Test Cast Name",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// The name that only the copy has.
const COPY_NAME: &str = "Test Copy Name";

/// "Copy target spell, except the copy's name is Test Copy Name." for {0}.
static RENAMER: CardDef = vellum_card::card(
    "Test Renamer",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&copy_spell_except(target(), ExceptIx::new(0)))],
        excepts: &[CopyException(&[CopyChange::Name(COPY_NAME)])],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A split card without fuse, each half an instant for {0} that does nothing.
static SPLIT: CardDef = CardDef {
    name: "Test Near // Test Far",
    shape: vellum_card::definition::Shape::Split { fuse: false },
    faces: &[half("Test Near"), half("Test Far")],
    tokens: &[],
};

const NOTHING_HAPPENS: &[Ability] = &[Ability::spell()];

const fn half(name: &'static str) -> Face {
    Face {
        name,
        types: Types::INSTANT,
        abilities: NOTHING_HAPPENS,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static CARDS: CardTable = CardTable::new(&[&LAND, &READER, &NOTHING, &RENAMER, &SPLIT]);

/// A game in which a spell was cast and copied under another name. The copy is on the stack.
fn copied(readers: usize) -> Game {
    let mut deck = vec![(16, LAND.name), (2, NOTHING.name), (2, RENAMER.name)];
    if readers > 0 {
        deck.push((readers.try_into().unwrap(), READER.name));
    }
    let mut g = Game::with(&CARDS, &deck, Profile::EXACT);
    let spell = g.give(g.me, NOTHING.name, Zone::Hand);
    let renamer = g.give(g.me, RENAMER.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(cast(renamer));
    // The only other spell on the stack may be targeted without asking.
    if g.current().kind == DecisionKind::Target {
        g.pick_object(spell);
    }
    g.pass_both();
    let copy = (g.s.stack().iter().rev()).find_map(StackEntry::spell);
    let copy = copy.expect("the copy is on the stack").slot;
    assert!(g.s.names_of(&g.t, copy).own().eq([COPY_NAME]));
    g
}

#[test]
fn a_copy_that_was_not_cast_adds_no_name() {
    let g = copied(1);
    let noted = |name| g.s.shares_name_with_cast(&g.t, [Some(name), None].into());
    assert!(noted(NOTHING.name));
    assert!(noted(RENAMER.name));
    assert!(!noted(COPY_NAME));
    assert!(!g.s.shares_name_with_cast(&g.t, [None, None].into()));
}

/// A split card in a hand has both halves' names, but the spell cast has only its own half's (see
/// CR 709.3b), so the other half is not offered.
#[test]
fn only_the_half_that_was_cast_is_offered_of_a_split_card() {
    let mut g = Game::with(
        &CARDS,
        &[(16, LAND.name), (2, SPLIT.name), (1, READER.name)],
        Profile::EXACT,
    );
    let reader = g.give(g.me, READER.name, Zone::Battlefield);
    let first = g.give(g.me, SPLIT.name, Zone::Hand);
    let second = g.give(g.me, SPLIT.name, Zone::Hand);
    let far = |slot| Opt::Cast {
        slot,
        face: FaceIx::BACK,
        costs: Castings::NONE,
    };
    g.pick(far(first));
    g.pass_both();
    g.pick(Opt::Activate {
        slot: reader,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    let offer = g.current();
    assert_eq!(offer.kind, DecisionKind::CastOffer);
    let casts: Vec<Opt> = (0..offer.len())
        .filter_map(|i| offer.candidates.option(Choice(i.try_into().unwrap())))
        .filter(|option| matches!(option, Opt::Cast { .. }))
        .collect();
    assert_eq!(casts, [far(second)]);
}

#[test]
fn a_game_whose_cards_do_not_ask_notes_no_name() {
    let g = copied(0);
    assert!(!g.s.shares_name_with_cast(&g.t, [Some(NOTHING.name), None].into()));
    assert!(!g.s.shares_name_with_cast(&g.t, [Some(RENAMER.name), None].into()));
}

/// Each name is noted of the player who cast the spell, and it is still the name of a spell cast this
/// turn once that player has left the game.
#[test]
fn a_name_is_the_casters_and_outlasts_their_leaving() {
    let mut g = copied(1);
    let opponent = g.s.next_player(g.me);
    let name = [Some(NOTHING.name), None].into();
    assert!(g.s.player_cast_name(&g.t, g.me, name));
    assert!(!g.s.player_cast_name(&g.t, opponent, name));
    g.s.end_effects_of_departed(&g.t, g.me);
    assert!(g.s.shares_name_with_cast(&g.t, name));
}
