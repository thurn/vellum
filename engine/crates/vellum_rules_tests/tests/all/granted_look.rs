//! "You may look at the top card of your library any time." granted to a permanent, as an
//! Equipment gives it to the creature it equips ([CR 109.5]): "The words “you” and “your” on an
//! object refer to the object’s controller". So the player who controls the creature looks,
//! whoever controls the Equipment.
//!
//! [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095

use vellum_card::prelude::{
    Ability, CardDef, Condition, Face, Filter, Governed, LayerSpec, Modification, Objects,
    PlayerRules, Players, RuleChange, Types, When, Zone as CardZone, card,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::table::{Capability, TableError};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, GameTable, Profile};

const fn rule(players: Players, what: PlayerRules) -> RuleChange {
    RuleChange {
        players,
        what: Governed::Player(what),
        when: When::AsUsual,
    }
}

/// "Equipped creature has [the face's first grant]."
static EQUIPPED: [Ability; 1] = [Ability::static_ability(&LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[Modification::grant(0)],
})];

const LOOK: PlayerRules = PlayerRules::LOOK_AT_TOP_OF_LIBRARY;

/// "Equipped creature has 'You may look at the top card of your library any time.'"
static LAMP: CardDef = card(
    "Test Lamp",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&EQUIPPED)
        .grants(&[Ability::rule_change(&rule(Players::You, LOOK))])],
);

/// "Creatures lose all abilities."
static HUSH: CardDef = card(
    "Test Hush",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: CardZone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &LAMP, &HUSH]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (8, "Test Bear"),
    (2, "Test Lamp"),
    (2, "Test Hush"),
];

/// A game in which the first player controls a lamp and each player has a creature: the lamp and
/// the two creatures.
fn game() -> (Game, Slot, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let lamp = g.give(me, "Test Lamp", Zone::Battlefield);
    let mine = g.give(me, "Test Bear", Zone::Battlefield);
    let theirs = g.give(them, "Test Bear", Zone::Battlefield);
    (g, lamp, mine, theirs)
}

/// Puts on top of `player`'s library a card of it that no player has seen: the cards of the opening
/// hand, which its owner knows, lie at the bottom.
fn unseen_top(g: &mut Game, player: Seat) -> Slot {
    let slot = (g.s.library(player).iter().copied())
        .find(|&slot| !g.s.knows(g.me, slot) && !g.s.knows(g.them, slot))
        .expect("a card nobody has seen");
    g.s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Top)
        .unwrap();
    slot
}

#[test]
fn the_equipped_creatures_controller_looks_and_the_opponent_does_not() {
    let (mut g, lamp, mine, _) = game();
    let (me, them) = (g.me, g.them);
    let first = unseen_top(&mut g, me);
    let other = unseen_top(&mut g, them);
    g.decide();
    assert!(!g.s.knows(me, first), "a lamp attached to nothing");

    g.s.board().attach(lamp, mine);
    g.decide();
    assert!(g.s.knows(me, first) && !g.s.knows(them, first));
    assert!(!g.s.knows(me, other) && !g.s.knows(them, other));

    // The look goes on for each new top card, on the opponent's turn too.
    let next = unseen_top(&mut g, me);
    g.main(them);
    g.decide();
    assert!(g.s.knows(me, next));
}

#[test]
fn an_opponents_equipped_creature_lets_the_opponent_look() {
    let (mut g, lamp, _, theirs) = game();
    let (me, them) = (g.me, g.them);
    let my_top = unseen_top(&mut g, me);
    let their_top = unseen_top(&mut g, them);
    g.s.board().attach(lamp, theirs);
    g.decide();
    assert!(g.s.knows(them, their_top) && !g.s.knows(me, their_top));
    assert!(!g.s.knows(me, my_top) && !g.s.knows(them, my_top));
}

/// The look ends with the ability, but a card already seen stays known.
#[test]
fn a_creature_without_abilities_lets_nobody_look() {
    let (mut g, lamp, mine, _) = game();
    let me = g.me;
    g.s.board().attach(lamp, mine);
    let seen = unseen_top(&mut g, me);
    g.decide();
    assert!(g.s.knows(me, seen));

    g.give(me, "Test Hush", Zone::Battlefield);
    let unseen = unseen_top(&mut g, me);
    g.decide();
    assert!(!g.s.knows(me, unseen));
    assert!(g.s.knows(me, seen));
}

/// The scan of what permanents are granted runs only in a game whose cards grant the look.
#[test]
fn only_a_game_with_the_grant_reads_for_it() {
    static PLAIN: CardTable = CardTable::new(&[&LAND, &BEAR]);
    let with = Game::with(&CARDS, DECK, Profile::EXACT);
    assert!(with.t.can(Capability::GrantsLibraryLook) && with.t.looks_any_time());
    let without = Game::with(
        &PLAIN,
        &[(30, "Test Land"), (8, "Test Bear")],
        Profile::EXACT,
    );
    assert!(!without.t.can(Capability::GrantsLibraryLook) && !without.t.looks_any_time());
}

/// Any other granted rule about a player would do nothing, so its card is refused.
#[test]
fn a_table_refuses_other_granted_rules_about_players() {
    static YOUR_TURN: Condition = Condition::TurnOf(Players::You);
    static GRANTS: [[Ability; 1]; 4] = [
        [Ability::rule_change(&rule(Players::EachPlayer, LOOK))],
        [Ability::rule_change(&rule(
            Players::You,
            PlayerRules::TOP_CARD_REVEALED,
        ))],
        [Ability::rule_change(&rule(
            Players::You,
            LOOK.union(PlayerRules::NO_MAXIMUM_HAND_SIZE),
        ))],
        [Ability::rule_change(&rule(Players::You, LOOK)).only_if(&YOUR_TURN)],
    ];
    for grants in &GRANTS {
        let faces = Box::leak(Box::new([Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&EQUIPPED)
            .grants(grants)]));
        let def: &'static CardDef = Box::leak(Box::new(card("Test Other Lamp", faces)));
        let cards = Box::leak(Box::new(CardTable::new(Box::leak(Box::new([def])))));
        let deck: &Decklist = &[(1, "Test Other Lamp")];
        assert_eq!(
            GameTable::new(Format::CONSTRUCTED, cards, [deck, deck]).err(),
            Some(TableError::Granted {
                card: "Test Other Lamp"
            }),
            "{:?}",
            grants[0].rule()
        );
    }
}
