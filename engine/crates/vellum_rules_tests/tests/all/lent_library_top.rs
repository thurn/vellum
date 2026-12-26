//! Abilities lent by the top card of a library ([`LentFrom::LibraryTop`]): "As long as the top card
//! of your library is a Goblin card, this creature has all activated abilities of that card." The
//! card lends while every player knows it, and nothing while a spell is being cast from that library
//! (CR 401.5), so it never helps to pay for itself.

use vellum_card::effect::build::{gain_life, you};
use vellum_card::prelude::{
    Ability, CardDef, Face, Filter, Governed, ManaCost, PlayerRules, Players, RuleChange, Subtype,
    Subtypes, TargetKind, TargetSpec, Types, When, card, mana,
};
use vellum_card::{
    Cost, LayerSpec, Lends, Lent, LentFrom, ManaColor, ManaSet, Modification, ObjectAbility,
    Objects,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::continuous::layers;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Pending, Zone};
use crate::facade::{CardTable, Decklist, Opt, Profile, reference};

const GOBLIN: Filter = Filter::Subtype(Subtype::Goblin);
const GOBLINS: Subtypes = Subtypes::of(&[Subtype::Goblin]);

const REVEALED: Ability = Ability::rule_change(&RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
    when: When::AsUsual,
});

const CASTS_GOBLINS: Ability = Ability::rule_change(&RuleChange {
    players: Players::You,
    what: Governed::CastFromLibraryTop {
        spells: GOBLIN,
        pay_life: false,
    },
    when: When::AsUsual,
});

const HAS_ITS_ABILITIES: Ability = Ability::static_ability(&LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::Lend(&Lent {
        from: LentFrom::LibraryTop(GOBLIN),
        which: Lends::Activated,
    })],
});

/// "Play with the top card of your library revealed. You may cast Goblin spells from the top of your
/// library. As long as the top card of your library is a Goblin card, this creature has all
/// activated abilities of that card."
static SCOUT: CardDef = card(
    "Test Scout",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[REVEALED, CASTS_GOBLINS, HAS_ITS_ABILITIES])],
);

/// The Scout without its first ability.
static BLIND: CardDef = card(
    "Test Blind Scout",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[HAS_ITS_ABILITIES])],
);

const fn goblin(cost: &str, abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(mana(cost))
        .types(Types::CREATURE)
        .subtypes(GOBLINS)
        .power_toughness(1, 1)
        .abilities(abilities)
}

/// A Goblin with "{0}: You gain 2 life."
static HEALER: CardDef = card(
    "Test Healer",
    &[goblin(
        "{G}",
        &[Ability::activated(Cost::NONE).effect(&gain_life(you(), 2))],
    )],
);

/// A Goblin with "{T}: Add {G}.", which costs {G} itself.
static GROVE: CardDef = card(
    "Test Grove Goblin",
    &[goblin(
        "{G}",
        &[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))],
    )],
);

/// A creature with "{0}: You gain 2 life." that is no Goblin.
static ELF: CardDef = card(
    "Test Elf",
    &[Face::EMPTY
        .cost(mana("{G}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::activated(Cost::NONE).effect(&gain_life(you(), 2))])],
);

/// A free Goblin sorcery that targets a creature, so that casting it pauses for the target.
static PRANK: CardDef = card(
    "Test Prank",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::KINDRED.union(Types::SORCERY))
        .subtypes(GOBLINS)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )])
            .effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SCOUT, &BLIND, &HEALER, &GROVE, &ELF, &PRANK]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Scout"),
    (2, "Test Blind Scout"),
    (4, "Test Healer"),
    (4, "Test Grove Goblin"),
    (4, "Test Elf"),
    (4, "Test Prank"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Shows the card in `slot` to every player.
fn reveal(g: &mut Game, slot: Slot) {
    let me = g.me;
    g.s.reveal(&mut Sink::off(), me, slot);
}

/// How many abilities the permanent in `slot` borrows now.
fn lent(g: &mut Game, slot: Slot) -> usize {
    layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    reference::check_references(&g.s, &g.t).unwrap();
    (g.s.abilities(&g.t, slot))
        .filter(|(ability, _)| matches!(ability, ObjectAbility::Lent(..)))
        .count()
}

fn life(g: &Game, player: Seat) -> i64 {
    use vellum_kernel::Number as _;
    g.s.player(player).life().to_i64()
}

#[test]
fn a_permanent_has_the_activated_abilities_of_a_goblin_on_top() {
    let mut g = game();
    let me = g.me;
    let scout = g.give(me, "Test Scout", Zone::Battlefield);
    g.on_top(me, "Test Healer");
    g.decide();
    assert_eq!(lent(&mut g, scout), 1);
    let before = life(&g, me);
    g.pick(Opt::Activate {
        slot: scout,
        ability: ObjectAbility::Lent(0, 0),
    });
    // The ability is on the stack whatever becomes of the card (CR 113.7a).
    g.on_top(me, "Test Elf");
    g.pass_both();
    assert_eq!(life(&g, me), before + 2);
    // A card that is no Goblin lends nothing, though the layers have nothing to apply again.
    g.decide();
    assert_eq!(lent(&mut g, scout), 0);
    g.on_top(me, "Test Healer");
    g.decide();
    assert_eq!(lent(&mut g, scout), 1);
}

#[test]
fn only_a_card_that_every_player_knows_lends() {
    let mut g = game();
    let me = g.me;
    let blind = g.give(me, "Test Blind Scout", Zone::Battlefield);
    let top = g.on_top(me, "Test Healer");
    g.s.look(
        &mut Sink::off(),
        me,
        crate::facade::bitboard::Bitboard::single(top),
    );
    assert_eq!(lent(&mut g, blind), 0);
    reveal(&mut g, top);
    assert_eq!(lent(&mut g, blind), 1);
}

#[test]
fn two_permanents_have_the_abilities_of_their_own_library_alone() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = [(); 2].map(|()| g.give(me, "Test Scout", Zone::Battlefield));
    let theirs = g.give(them, "Test Scout", Zone::Battlefield);
    g.on_top(me, "Test Healer");
    g.on_top(them, "Test Elf");
    g.decide();
    assert_eq!(mine.map(|scout| lent(&mut g, scout)), [1, 1]);
    assert_eq!(lent(&mut g, theirs), 0);
}

#[test]
fn a_mana_ability_of_the_top_card_pays_for_a_card_in_hand_but_not_for_itself() {
    let mut g = game();
    let me = g.me;
    let scout = g.give(me, "Test Scout", Zone::Battlefield);
    let elf = g.give(me, "Test Elf", Zone::Hand);
    let top = g.on_top(me, "Test Grove Goblin");
    g.decide();
    assert_eq!(lent(&mut g, scout), 1);
    // The Goblin is on the stack before anything is paid for it, and lends nothing from there.
    assert!(!g.offers_cast(top));
    assert!(g.offers_cast(elf));
    g.pick(cast(elf));
    assert_eq!(g.s.object(elf).zone(), Zone::Stack);
    assert!(g.s.object(scout).is_tapped());
}

#[test]
fn a_goblin_on_top_is_cast_with_other_mana() {
    let mut g = game();
    let me = g.me;
    let scout = g.give(me, "Test Scout", Zone::Battlefield);
    // Its own mana ability, not one that the Scout borrows.
    let grove = g.give(me, "Test Grove Goblin", Zone::Battlefield);
    // The next card is known already, and lends nothing before the spell becomes cast.
    let next = g.on_top(me, "Test Grove Goblin");
    let top = g.on_top(me, "Test Healer");
    reveal(&mut g, next);
    g.decide();
    assert!(g.offers_cast(top));
    g.pick(cast(top));
    assert!(g.s.object(grove).is_tapped());
    assert!(!g.s.object(scout).is_tapped());
    assert_eq!(lent(&mut g, scout), 1);
}

#[test]
fn nothing_is_lent_while_a_spell_is_cast_from_the_library() {
    let mut g = game();
    let me = g.me;
    let scout = g.give(me, "Test Scout", Zone::Battlefield);
    let next = g.on_top(me, "Test Healer");
    let top = g.on_top(me, "Test Prank");
    reveal(&mut g, next);
    g.decide();
    g.pick(cast(top));
    // Its only target may have been chosen for it.
    if matches!(g.s.pending(), Pending::Casting(_)) {
        assert_eq!(lent(&mut g, scout), 0);
        g.pick_object(scout);
    }
    assert_eq!(lent(&mut g, scout), 1);
}
