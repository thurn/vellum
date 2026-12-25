//! A token added beside tokens of some card types only, as Worldwalker Helm's "If you would create
//! one or more artifact tokens, instead create those tokens plus an additional Map token.", with
//! test-only cards.
//!
//! Implements: none. Exercises CR 614.5, CR 616.1f and CR 707.9b.

use vellum_card::effect::build::create_copies_arriving;
use vellum_card::prelude::*;
use vellum_card::{Arrival, CopyChange, CopyException, ExceptIx, Replacement, Rewrite};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// A colorless 1/1 creature token, no artifact.
static SOLDIER: CardDef = card(
    "Test Soldier Token",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);
/// An artifact token.
static GEM: CardDef = card("Test Gem Token", &[Face::EMPTY.types(Types::ARTIFACT)]);
/// The artifact token that [`HELM`] adds.
static CHART: CardDef = card("Test Chart Token", &[Face::EMPTY.types(Types::ARTIFACT)]);

static HELM: CardDef = card(
    "Test Helm",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::plus_token_to(
            Players::You,
            Types::ARTIFACT,
            &CHART,
        ))])],
)
.creating(&[&CHART]);

/// "If one or more tokens would be created under your control, those tokens plus a Gem token are
/// created instead."
static JEWELER: CardDef = card(
    "Test Jeweler",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::plus_token(
            Players::You,
            &GEM,
        ))])],
)
.creating(&[&GEM]);

/// "If you would create one or more tokens, you may instead create that many tokens that are
/// copies of enchanted permanent."
static MOON: CardDef = card(
    "Test Moon",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().targeting(&[TargetSpec::permanent(Filter::Any)]),
            Ability::replacing(&Replacement::tokens_created(
                Players::You,
                Rewrite::MayCreateCopiesOf(Objects::AttachedTo),
            )),
        ])],
);

static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);
static BLADE: CardDef = card(
    "Test Blade",
    &[Face::EMPTY.cost(mana("{1}")).types(Types::ARTIFACT)],
);

/// A free sorcery with one instruction.
macro_rules! spell {
    ($name:literal, $effect:expr, $tokens:expr) => {
        card(
            $name,
            &[Face::EMPTY
                .cost(mana("{0}"))
                .types(Types::SORCERY)
                .abilities(&[Ability::spell().effect($effect)])],
        )
        .creating($tokens)
    };
}

static SOLDIERS: CardDef = spell!(
    "Test Soldiers",
    &create_tokens(you(), &SOLDIER, 2),
    &[&SOLDIER]
);
static GEMS: CardDef = spell!("Test Gems", &create_tokens(you(), &GEM, 2), &[&GEM]);
static GEMS_FOR_ALL: CardDef = spell!(
    "Test Gems For All",
    &create_tokens(Players::EachPlayer, &GEM, 1),
    &[&GEM]
);
/// "For each permanent you control, create a tapped token that's a copy of it."
static MIRRORS: CardDef = spell!(
    "Test Mirrors",
    &create_copies_arriving(
        Players::You,
        permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT)
            ]),
        ])),
        Amount::Fixed(1),
        None,
        &Arrival::TAPPED,
    ),
    &[]
);
/// "For each creature you control, create a token that's a copy of it, except it's an artifact in
/// addition to its other types."
static GILDED: CardDef = card(
    "Test Gilded",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&create_copies_arriving(
            Players::You,
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Types(Types::CREATURE),
            ])),
            Amount::Fixed(1),
            Some(ExceptIx::new(0)),
            &Arrival::NONE,
        ))])
        .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &HELM,
    &JEWELER,
    &MOON,
    &BEAR,
    &BLADE,
    &SOLDIERS,
    &GEMS,
    &GEMS_FOR_ALL,
    &MIRRORS,
    &GILDED,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, HELM.name),
    (1, JEWELER.name),
    (1, MOON.name),
    (1, BEAR.name),
    (1, BLADE.name),
    (1, SOLDIERS.name),
    (1, GEMS.name),
    (1, GEMS_FOR_ALL.name),
    (1, MIRRORS.name),
    (1, GILDED.name),
];

/// My permanents `mine`, then the free sorcery named `spell`, cast and resolved.
fn after(mine: &[&str], spell: &str) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in mine {
        g.give(g.me, name, Zone::Battlefield);
    }
    let slot = g.give(g.me, spell, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    g
}

/// The tokens named `token` that I control.
fn tokens(g: &Game, token: &CardDef) -> Vec<Slot> {
    (g.s.battlefield().iter().copied())
        .filter(|&slot| {
            g.s.object(slot).is_token()
                && g.s.controller(slot) == g.me
                && g.s.definition_name(&g.t, slot) == token.name
        })
        .collect()
}

/// How many of them there are, however many are one stack.
fn count(g: &Game, token: &CardDef) -> u64 {
    (tokens(g, token).into_iter())
        .map(|slot| g.s.multiplicity(slot))
        .sum()
}

#[test]
fn it_adds_one_token_to_artifact_tokens_and_none_to_others() {
    let g = after(&[HELM.name], SOLDIERS.name);
    assert_eq!((count(&g, &SOLDIER), count(&g, &CHART)), (2, 0));
    let g = after(&[HELM.name], GEMS.name);
    assert_eq!((count(&g, &GEM), count(&g, &CHART)), (2, 1));
    let g = after(&[HELM.name, HELM.name], GEMS.name);
    assert_eq!((count(&g, &GEM), count(&g, &CHART)), (2, 2));
}

/// Each player creates a token, and only mine gets one more.
#[test]
fn it_adds_nothing_to_another_players_tokens() {
    let mut g = after(&[HELM.name], GEMS_FOR_ALL.name);
    assert_eq!((count(&g, &GEM), count(&g, &CHART)), (1, 1));
    g.me = g.them;
    assert_eq!((count(&g, &GEM), count(&g, &CHART)), (1, 0));
}

/// Copies of a creature and of an artifact are one event with an artifact token among them, and
/// the token added arrives tapped as they do.
#[test]
fn one_artifact_among_several_kinds_is_enough() {
    let g = after(&[HELM.name, BEAR.name, BLADE.name], MIRRORS.name);
    assert_eq!((count(&g, &BEAR), count(&g, &BLADE)), (1, 1));
    let charts = tokens(&g, &CHART);
    assert_eq!(charts.len(), 1);
    assert!(g.s.object(charts[0]).is_tapped());
}

/// A copy "except it's an artifact in addition to its other types" is an artifact token.
#[test]
fn a_copy_that_an_exception_makes_an_artifact_counts() {
    let g = after(&[HELM.name, BEAR.name], MIRRORS.name);
    assert_eq!((count(&g, &BEAR), count(&g, &CHART)), (1, 0));
    let g = after(&[HELM.name, BEAR.name], GILDED.name);
    assert_eq!((count(&g, &BEAR), count(&g, &CHART)), (1, 1));
}

/// The artifact token that another replacement adds to creature tokens lets it apply next,
/// whichever of the two permanents was there first.
#[test]
fn an_artifact_token_that_another_effect_adds_counts() {
    for mine in [[HELM.name, JEWELER.name], [JEWELER.name, HELM.name]] {
        let g = after(&mine, SOLDIERS.name);
        assert_eq!((count(&g, &SOLDIER), count(&g, &GEM)), (2, 1));
        assert_eq!(count(&g, &CHART), 1);
    }
}

/// Tokens created as copies of an artifact instead are artifact tokens, to which it then applies
/// ([CR 616.1f]). It has applied already to artifact tokens that become copies.
///
/// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
#[test]
fn it_applies_to_tokens_made_copies_of_an_artifact_instead() {
    for (host, spell, charts) in [
        (BLADE.name, SOLDIERS.name, 1),
        (BEAR.name, SOLDIERS.name, 0),
        (BLADE.name, GEMS.name, 1),
    ] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        g.give(g.me, HELM.name, Zone::Battlefield);
        let copied = g.give(g.me, host, Zone::Battlefield);
        let moon = g.give(g.me, MOON.name, Zone::Battlefield);
        let (aura, enchanted) = (g.s.permanent_at(moon), g.s.permanent_at(copied));
        g.s.attach(aura.unwrap(), enchanted.unwrap());
        let slot = g.give(g.me, spell, Zone::Hand);
        g.pick(cast(slot));
        g.pass_both();
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::YesNo, "{host} {spell}");
        let yes = (0..d.len() as u16)
            .map(Choice)
            .find(|&c| d.candidates.option(c) == Some(Opt::Yes));
        g.choose(yes.unwrap());
        let made = if host == BLADE.name { &BLADE } else { &BEAR };
        assert_eq!(count(&g, made), 2, "{host} {spell}");
        assert_eq!(count(&g, &CHART), charts, "{host} {spell}");
    }
}
