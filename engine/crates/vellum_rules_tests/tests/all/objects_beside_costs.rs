//! Delve, convoke and improvise pay the mana of a spell that also takes a permanent or a card: "As
//! an additional cost to cast this spell, sacrifice a creature" or "behold an Elf and exile it." A
//! creature tapped for convoke can still be sacrificed, and a source that sacrificed itself for mana
//! can't ([CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h)): "Unpayable costs can't
//! be paid."

use vellum_card::prelude::*;
use vellum_card::{CostPart, SubtypeWords, card, mana};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::ids::{LargeSlot, SlotId as _};
use crate::facade::rng::SplitMix64;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Large, Opt, Profile, Replay, Scratch, Slot, Step,
    apply, next,
};

const PERMANENT: Face = Face {
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};
const ARTIFACT: Face = Face {
    types: Types::ARTIFACT,
    ..PERMANENT
};
const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(1),
    ..PERMANENT
};
const ELVEN: SubtypeWords = SubtypeWords::new(Subtypes::of(&[Subtype::Elf]));

const fn sorcery(additional_cost: &'static [CostPart]) -> Face {
    Face {
        types: Types::SORCERY,
        cost: mana("{3}"),
        additional_cost,
        ..PERMANENT
    }
}

static OFFERING: CardDef = card(
    "Test Offering",
    &[sorcery(&[CostPart::sacrifice(Filter::Types(
        Types::CREATURE,
    ))])],
);
static HERALD: CardDef = card(
    "Test Elf Herald",
    &[sorcery(&[CostPart::behold_and_exile(&Filter::Subtype(
        Subtype::Elf,
    ))])],
);
static SCRAPPING: CardDef = card(
    "Test Scrapping",
    &[sorcery(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT,
    ))])],
);

const fn gives(keyword: Keywords) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::GrantPayment {
            spells: Filter::Any,
            keyword,
        },
        when: When::AsUsual,
    }
}
static DELVE: RuleChange = gives(Keywords::DELVE);
static CONVOKE: RuleChange = gives(Keywords::CONVOKE);
static IMPROVISE: RuleChange = gives(Keywords::IMPROVISE);

/// "Spells you cast have delve," and the same of convoke and of improvise.
static DELVER: CardDef = card(
    "Test Delver",
    &[PERMANENT.abilities(&[Ability::rule_change(&DELVE)])],
);
static CONVOKER: CardDef = card(
    "Test Convoker",
    &[PERMANENT.abilities(&[Ability::rule_change(&CONVOKE)])],
);
static IMPROVISER: CardDef = card(
    "Test Improviser",
    &[PERMANENT.abilities(&[Ability::rule_change(&IMPROVISE)])],
);

static ELF: CardDef = card(
    "Test Elf",
    &[Face {
        subtypes: ELVEN,
        ..CREATURE
    }],
);
static HUMAN: CardDef = card("Test Human", &[CREATURE]);
/// An Elf with "Sacrifice this creature: Add {C}."
static SPAWN: CardDef = card(
    "Test Elf Spawn",
    &[Face {
        subtypes: ELVEN,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Colorless),
        )],
        ..CREATURE
    }],
);
/// "{T}, Sacrifice this artifact: Add one mana of any color."
static TREASURE: CardDef = card(
    "Test Treasure",
    &[ARTIFACT.abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::any_color(1),
    )])],
);
static RELIC: CardDef = card("Test Relic", &[ARTIFACT]);
/// "Sacrifice a creature: Add {C}."
static ALTAR: CardDef = card(
    "Test Altar",
    &[PERMANENT.abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
        ManaSet::one(ManaColor::Colorless),
    )])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &OFFERING,
    &HERALD,
    &SCRAPPING,
    &DELVER,
    &CONVOKER,
    &IMPROVISER,
    &ELF,
    &HUMAN,
    &SPAWN,
    &TREASURE,
    &RELIC,
]);
static ALTAR_CARDS: CardTable = CardTable::new(&[
    &LAND, &OFFERING, &HERALD, &DELVER, &CONVOKER, &ELF, &HUMAN, &SPAWN, &ALTAR,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Offering"),
    (2, "Test Elf Herald"),
    (2, "Test Scrapping"),
    (1, "Test Delver"),
    (1, "Test Convoker"),
    (1, "Test Improviser"),
    (4, "Test Elf"),
    (4, "Test Human"),
    (4, "Test Elf Spawn"),
    (4, "Test Treasure"),
    (4, "Test Relic"),
];
const ALTAR_DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Offering"),
    (2, "Test Elf Herald"),
    (1, "Test Delver"),
    (1, "Test Convoker"),
    (4, "Test Elf"),
    (4, "Test Human"),
    (4, "Test Elf Spawn"),
    (1, "Test Altar"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Gives the player to act these cards on the battlefield.
fn board(g: &mut Game, names: &[&str]) -> Vec<Slot> {
    (names.iter())
        .map(|name| g.give(g.me, name, Zone::Battlefield))
        .collect()
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

/// Answers the questions of a cast with the choices `pick` makes until its spell is cast.
fn finish(g: &mut Game, spell: Slot, pick: &mut dyn FnMut(usize) -> usize) {
    for _ in 0..40 {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            break;
        }
        g.choose(Choice::at(pick(d.len())));
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(zone(g, spell), Zone::Stack);
}

/// One land and two cards to delve pay {3}, and the Elf that is beheld or the creature that is
/// sacrificed pays the rest.
#[test]
fn delve_pays_beside_a_sacrifice_or_a_beheld_card() {
    for (name, from, to) in [
        ("Test Elf Herald", Zone::Hand, Zone::Exile),
        ("Test Elf Herald", Zone::Battlefield, Zone::Exile),
        ("Test Offering", Zone::Battlefield, Zone::Graveyard),
    ] {
        let mut g = game();
        board(&mut g, &["Test Delver", "Test Land"]);
        let spell = g.give(g.me, name, Zone::Hand);
        g.give(g.me, "Test Relic", Zone::Graveyard);
        g.give(g.me, "Test Relic", Zone::Graveyard);
        assert!(!g.offers_cast(spell), "{name} has nothing to take");
        let elf = g.give(g.me, "Test Elf", from);
        assert!(g.offers_cast(spell), "{name} takes an Elf from {from:?}");
        g.pick(cast(spell));
        finish(&mut g, spell, &mut |_| 0);
        assert_eq!(zone(&g, elf), to);
    }
}

/// The creature that convokes the spell is the one the spell then sacrifices or exiles.
#[test]
fn the_creature_that_convokes_is_then_sacrificed_or_exiled() {
    for (name, to) in [
        ("Test Offering", Zone::Graveyard),
        ("Test Elf Herald", Zone::Exile),
    ] {
        let mut g = game();
        board(&mut g, &["Test Convoker", "Test Land"]);
        let spell = g.give(g.me, name, Zone::Hand);
        let elf = g.give(g.me, "Test Elf", Zone::Battlefield);
        assert!(!g.offers_cast(spell), "{name} costs one more");
        g.give(g.me, "Test Land", Zone::Battlefield);
        assert!(g.offers_cast(spell), "{name}");
        g.pick(cast(spell));
        finish(&mut g, spell, &mut |_| 0);
        assert_eq!(zone(&g, elf), to);
    }
}

/// A creature or an artifact that must sacrifice itself for the last mana leaves nothing for the
/// other cost to take.
#[test]
fn a_source_that_uses_up_the_only_object_is_not_offered() {
    for (name, keyword, source, spare) in [
        (
            "Test Offering",
            "Test Delver",
            "Test Elf Spawn",
            "Test Human",
        ),
        (
            "Test Elf Herald",
            "Test Delver",
            "Test Elf Spawn",
            "Test Elf",
        ),
        (
            "Test Scrapping",
            "Test Delver",
            "Test Treasure",
            "Test Relic",
        ),
        (
            "Test Scrapping",
            "Test Convoker",
            "Test Treasure",
            "Test Relic",
        ),
    ] {
        let mut g = game();
        let human = keyword == "Test Convoker";
        board(&mut g, &[keyword, "Test Land", source]);
        let spell = g.give(g.me, name, Zone::Hand);
        if human {
            board(&mut g, &["Test Human"]);
        } else {
            g.give(g.me, "Test Land", Zone::Graveyard);
        }
        assert!(!g.offers_cast(spell), "{name} with {source} alone");
        let spare = board(&mut g, &[spare])[0];
        assert!(g.offers_cast(spell), "{name} with {source} and another");
        g.pick(cast(spell));
        finish(&mut g, spell, &mut |_| 0);
        assert_ne!(zone(&g, spare), Zone::Battlefield);
    }
}

/// A Treasure tapped for improvise is still there to be sacrificed.
#[test]
fn a_treasure_improvises_and_is_then_sacrificed() {
    let mut g = game();
    let treasure = board(
        &mut g,
        &["Test Improviser", "Test Land", "Test Land", "Test Treasure"],
    )[3];
    let spell = g.give(g.me, "Test Scrapping", Zone::Hand);
    assert!(g.offers_cast(spell));
    g.pick(cast(spell));
    assert_eq!(zone(&g, spell), Zone::Stack);
    finish(&mut g, spell, &mut |_| 0);
    assert_eq!(zone(&g, treasure), Zone::Graveyard);
}

/// What a seeded board holds, by the names of the cards.
struct Board {
    lands: usize,
    humans: usize,
    elves: usize,
    spawns: usize,
    treasures: usize,
    relics: usize,
    delved: usize,
    elf_in_hand: bool,
}

impl Board {
    /// The most generic mana that can be paid for the spell `name` with its other cost paid after:
    /// each land, card to delve, object tapped by the keyword and source used up is worth one.
    /// `None` where nothing can pay the other cost.
    fn most(&self, name: &str, convoke: bool, improvise: bool) -> Option<usize> {
        // Those the other cost can take that no mana ability uses up, and those one can.
        let (lasting, used_up, tapped_for_it) = match name {
            "Test Offering" => (self.humans + self.elves, self.spawns, convoke),
            "Test Elf Herald" => (
                self.elves + usize::from(self.elf_in_hand),
                self.spawns,
                convoke,
            ),
            _ => (self.relics, self.treasures, improvise),
        };
        if lasting + used_up == 0 {
            return None;
        }
        let keywords = if convoke { self.humans + self.elves } else { 0 }
            + if improvise { self.relics } else { 0 };
        // The last source is left for the other cost, and pays only if the keyword taps it.
        let left = usize::from(lasting == 0 && !tapped_for_it);
        Some(self.lands + self.delved + keywords + self.spawns + self.treasures - left)
    }
}

/// On seeded boards, each spell is offered exactly when counting says it can be paid for, and every
/// sequence of the answers it offers ends with it cast.
#[test]
fn every_offered_cast_can_be_finished() {
    let mut rng = SplitMix64::new(47);
    let (mut cast_count, mut refused) = (0, 0);
    for round in 0..240 {
        let mut g = game();
        let mut keyword = |g: &mut Game, name| {
            let has = rng.below(2) == 0;
            if has {
                board(g, &[name]);
            }
            has
        };
        let delve = keyword(&mut g, "Test Delver");
        // A spell with both taps by convoke alone, so a board gives it one of them.
        let convoke = keyword(&mut g, "Test Convoker");
        let improvise = !convoke && keyword(&mut g, "Test Improviser");
        let mut some = |g: &mut Game, name: &str, most: u64, zone| {
            let n = rng.below(most + 1) as usize;
            for _ in 0..n {
                g.give(g.me, name, zone);
            }
            n
        };
        let mut held = Board {
            lands: some(&mut g, "Test Land", 1, Zone::Battlefield),
            humans: some(&mut g, "Test Human", 1, Zone::Battlefield),
            elves: some(&mut g, "Test Elf", 1, Zone::Battlefield),
            spawns: some(&mut g, "Test Elf Spawn", 2, Zone::Battlefield),
            treasures: some(&mut g, "Test Treasure", 2, Zone::Battlefield),
            relics: some(&mut g, "Test Relic", 1, Zone::Battlefield),
            delved: some(&mut g, "Test Land", 2, Zone::Graveyard),
            elf_in_hand: some(&mut g, "Test Elf", 1, Zone::Hand) == 1,
        };
        if !delve {
            held.delved = 0;
        }
        let names = ["Test Offering", "Test Elf Herald", "Test Scrapping"];
        let spells = names.map(|name| (name, g.give(g.me, name, Zone::Hand)));
        for (name, spell) in spells {
            let payable = held.most(name, convoke, improvise).is_some_and(|n| n >= 3);
            assert_eq!(g.offers_cast(spell), payable, "{name} in round {round}");
            refused += usize::from(!payable);
        }
        let castable: Vec<Slot> = (spells.into_iter())
            .map(|(_, spell)| spell)
            .filter(|&spell| g.offers_cast(spell))
            .collect();
        if castable.is_empty() {
            continue;
        }
        let spell = castable[rng.below(castable.len() as u64) as usize];
        g.pick(cast(spell));
        finish(&mut g, spell, &mut |n| rng.below(n as u64) as usize);
        cast_count += 1;
    }
    assert!(
        cast_count > 60 && refused > 60,
        "{cast_count} cast, {refused} refused"
    );
}

/// Beside "Sacrifice a creature: Add {C}", the creature the spell takes is not given for mana.
#[test]
fn a_mana_ability_that_takes_a_creature_leaves_the_last_one() {
    let mut rng = SplitMix64::new(53);
    for keyword in ["Test Delver", "Test Convoker"] {
        for name in ["Test Offering", "Test Elf Herald"] {
            for (lands, elves, payable) in [(1, 1, false), (1, 2, true), (2, 1, false)] {
                let convoke = keyword == "Test Convoker";
                let mut g = Game::with(&ALTAR_CARDS, ALTAR_DECK, Profile::EXACT);
                board(&mut g, &[keyword, "Test Altar"]);
                board(&mut g, &vec!["Test Land"; lands]);
                board(&mut g, &vec!["Test Elf"; elves]);
                if !convoke && elves == 2 {
                    g.give(g.me, "Test Land", Zone::Graveyard);
                }
                let spell = g.give(g.me, name, Zone::Hand);
                // One Elf convokes and is then taken, which the Altar can't do.
                let payable = payable || (convoke && lands + elves >= 3);
                assert_eq!(g.offers_cast(spell), payable, "{keyword}, {name}, {elves}");
                if payable {
                    g.pick(cast(spell));
                    finish(&mut g, spell, &mut |n| rng.below(n as u64) as usize);
                }
            }
        }
    }
}

/// Two Treasure tokens in one slot: one makes mana and the other is sacrificed. One alone can't do
/// both.
#[test]
fn one_token_of_a_stack_is_kept_for_the_other_cost() {
    for (tokens, payable) in [(1, false), (2, true), (3, true)] {
        let mut g = game();
        board(&mut g, &["Test Convoker", "Test Land", "Test Human"]);
        let spell: LargeSlot = (g.give(g.me, "Test Scrapping", Zone::Hand).to()).unwrap();
        let mut s = g.s.widen();
        super::mana_stacks::token_stack(&g.t, &mut s, g.me, &TREASURE, tokens);
        let mut x = Scratch::<Large>::new();
        let Step::Decide(d) = next(&mut s, &g.t, &mut x, &mut Replay) else {
            panic!("expected priority");
        };
        let offer = (0..d.len()).map(Choice::at).find(
            |&c| matches!(d.candidates.option(c), Some(Opt::Cast { slot, .. }) if slot == spell),
        );
        assert_eq!(offer.is_some(), payable, "{tokens} tokens");
        let Some(offer) = offer else { continue };
        apply(&mut s, &g.t, &mut x, &mut Replay, offer);
        for _ in 0..20 {
            let d = crate::facade::engine::decision(&s, &g.t, &mut x.events).unwrap();
            if d.kind == DecisionKind::Priority {
                break;
            }
            assert_ne!(d.prompt.purpose, Purpose::Delve);
            apply(&mut s, &g.t, &mut x, &mut Replay, Choice(0));
        }
        assert_eq!(s.object(spell).zone(), Zone::Stack, "{tokens} tokens");
    }
}
