//! "Put a card exiled with this into its owner's graveyard" as the cost of an ability
//! ([`CostPart::exiled_with_this_to_graveyard`]), with test-only cards: which cards pay, how a
//! face-down card pays for a player who may not look at it (CR 406.4), and what the effect reads of
//! the card that paid, "counter target spell if it has the same name as that card", once it has
//! moved again (CR 608.2h).

use vellum_card::ObjectAbility;
use vellum_card::effect::build::{
    counter, exile, exile_linked, gain_life, if_then, permanents, sequence, target, target_player,
    top_of_library, you,
};
use vellum_card::prelude::*;

use super::super::LAND;
use super::super::cast::{Game, cast, index_of};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

static SPELL: CardDef = card(
    "Test Spell",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const COUNTERS: Ability =
    Ability::activated(Cost::of_parts(&[CostPart::exiled_with_this_to_graveyard()]))
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::Is(
                target(),
                Filter::SameNameAs(&Objects::Paid(CostAction::PutExiledWithThis)),
            ),
            &counter(target()),
        ));

/// "{0}: Exile the top two cards of target player's library face down." and "Put a card exiled with this
/// artifact into its owner's graveyard: Counter target spell if it has the same name as that card."
/// No player may look at the cards. The third ability asks for {1} too.
static HIDER: CardDef = card(
    "Test Hider",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::player())
                .effect(&Effect::Keyword(&KeywordEffect::FaceDown(
                    FaceDownEffect::ExileFaceDownLinked(top_of_library(&target_player(), 2)),
                ))),
            COUNTERS,
            Ability::activated(Cost::of(
                mana("{1}"),
                &[CostPart::exiled_with_this_to_graveyard()],
            ))
            .effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// [`HIDER`], but it exiles the cards face up.
static SHOWER: CardDef = card(
    "Test Shower",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::player())
                .effect(&exile_linked(top_of_library(&target_player(), 2))),
            COUNTERS,
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{0}: Exile all cards from all graveyards. Exile all lands."
static SWEEPER: CardDef = card(
    "Test Sweeper",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(Objects::All {
                zone: vellum_card::Zone::Graveyard,
                filter: Filter::Any,
            }),
            exile(permanents(Filter::Types(Types::LAND))),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&SPELL, &HIDER, &SHOWER, &SWEEPER, &LAND]);
const DECK: &Decklist = &[
    (20, "Test Spell"),
    (4, "Test Hider"),
    (4, "Test Shower"),
    (4, "Test Sweeper"),
    (28, "Test Land"),
];

fn activate(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    }
}

/// `source`'s first ability, activated by `g.me`, exiles a land and a spell from the top of `owner`'s
/// library.
fn exile_two(g: &mut Game, source: Slot, owner: Seat) -> [Slot; 2] {
    let exiled = [LAND.name, SPELL.name].map(|name| g.on_top(owner, name));
    g.main(g.me);
    g.pick(activate(source, 0));
    g.pick(Opt::Player(owner));
    g.pass_both();
    for card in exiled {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
    }
    exiled
}

/// A player who may look at none of the cards picks the pile, and a random card of it pays. The
/// effect reads the card that went to the graveyard and not the one that stood for the pile, so
/// the spell is countered exactly when the card with its name paid.
#[test]
fn a_hidden_card_pays_at_random_and_is_the_one_the_effect_reads() {
    let mut countered = Vec::new();
    for seed in 0..8 {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let hider = g.give(g.me, HIDER.name, Zone::Battlefield);
        let them = g.them;
        let exiled = exile_two(&mut g, hider, them);
        assert!(exiled.iter().all(|&card| !g.s.knows(g.me, card)));
        let spell = g.give(g.me, SPELL.name, Zone::Hand);
        g.s.reseed(seed);
        g.pick(cast(spell));
        // The one pile is no choice.
        g.pick(activate(hider, 1));
        let paid = exiled.map(|card| g.s.object(card).zone() == Zone::Graveyard);
        assert_ne!(paid[0], paid[1], "one card of the pile pays");
        g.pass_both();
        assert_eq!(g.s.stack().is_empty(), paid[1], "the names agree");
        countered.push(paid[1]);
    }
    assert!(
        countered.contains(&true) && countered.contains(&false),
        "{countered:?}"
    );
}

/// See CR 406.4: a random card is not revealed until the whole cost is paid, so the mana is paid
/// before any card moves. The player saw these cards before they were exiled, and so is asked which
/// one pays.
#[test]
fn a_hidden_card_is_seen_only_once_the_mana_is_paid() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let hider = g.give(g.me, HIDER.name, Zone::Battlefield);
    let me = g.me;
    let exiled = exile_two(&mut g, hider, me);
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    g.pick(activate(hider, 2));
    assert_eq!(g.current().prompt.purpose, Purpose::Process);
    assert!(g.s.object(land).is_tapped());
    assert_eq!(exiled.map(|card| g.s.object(card).zone()), [Zone::Exile; 2]);
    g.pick_object(exiled[0]);
    let zones = exiled.map(|card| g.s.object(card).zone());
    assert_eq!(zones, [Zone::Graveyard, Zone::Exile]);
}

/// The card that paid leaves the graveyard before the ability resolves, and its name is the one it
/// had there.
#[test]
fn the_name_is_read_of_a_card_that_has_moved_again() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let shower = g.give(g.me, SHOWER.name, Zone::Battlefield);
    let sweeper = g.give(g.me, SWEEPER.name, Zone::Battlefield);
    let me = g.me;
    let exiled = exile_two(&mut g, shower, me);
    let spell = g.give(g.me, SPELL.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(activate(shower, 1));
    g.pick_object(exiled[1]);
    assert_eq!(g.s.object(exiled[1]).zone(), Zone::Graveyard);
    g.pick(activate(sweeper, 0));
    g.pass_both();
    assert_eq!(g.s.object(exiled[1]).zone(), Zone::Exile);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

/// Only the cards that this permanent exiled pay, whoever owns them, not another's of the same name.
#[test]
fn only_cards_exiled_with_the_permanent_itself_pay() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let first = g.give(g.me, SHOWER.name, Zone::Battlefield);
    let second = g.give(g.me, SHOWER.name, Zone::Battlefield);
    let theirs = [LAND.name, LAND.name].map(|name| g.on_top(g.them, name));
    g.give(g.them, SPELL.name, Zone::Exile);
    g.main(g.me);
    g.pick(activate(first, 0));
    g.pick(Opt::Player(g.them));
    g.pass_both();
    let spell = g.give(g.me, SPELL.name, Zone::Hand);
    g.pick(cast(spell));
    let offers = g.current();
    assert!(index_of(&offers, activate(first, 1)).is_some());
    assert!(index_of(&offers, activate(second, 1)).is_none());
    g.pick(activate(first, 1));
    let paid = (theirs.iter()).filter(|&&card| g.s.object(card).zone() == Zone::Graveyard);
    assert_eq!(paid.count(), 1);
}
