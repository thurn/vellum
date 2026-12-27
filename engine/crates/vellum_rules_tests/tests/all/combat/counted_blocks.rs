//! Creatures that may block an additional creature for each of some objects (see CR 509.1a), with
//! test-only cards: "This creature can block an additional creature each combat for each Equipment
//! attached to this creature.", the same said by an Aura of the creature it enchants, and by a
//! creature of each creature its controller controls. The number is counted as blockers are
//! declared, and each declaration is compared with the independent enumerating reference
//! (`crate::facade::reference::verify_all_paths`).

use super::{Game, options, stop_at};
use crate::facade::card::{
    Ability, CardDef, Face, Objects, Players, RuleChange, Subtype, Subtypes, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::reference::verify_all_paths;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Continuous, Duration, LayerChange, Pending, Zone};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, DecisionKind, Decklist, GameTable, Opt, PlayerSet, TurnStep, combat,
};
use vellum_card::{Amount, Governed, When};
use vellum_kernel::format::Format;

const YOUR_CREATURES: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
};
static ITS_EQUIPMENT: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Subtype(Subtype::Equipment),
        Filter::AttachedTo(&Objects::This),
    ]),
});

const fn blocks(who: Objects, more: &'static Amount) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::BlockAdditionalAmount(who, more),
        when: When::AsUsual,
    }
}

static OWN: RuleChange = blocks(Objects::This, &ITS_EQUIPMENT);
static HOSTS: RuleChange = blocks(Objects::AttachedTo, &Amount::Count(&YOUR_CREATURES));
static EVERYONES: RuleChange = blocks(YOUR_CREATURES, &ITS_EQUIPMENT);
static ENCHANT: TargetSpec = TargetSpec::creature();

const fn creature(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 6)
        .abilities(abilities)
}

static PLAIN: CardDef = vellum_card::card("Plain", &[creature(&[])]);
static LEGION: CardDef = vellum_card::card("Legion", &[creature(&[Ability::rule_change(&OWN)])]);
static CAPTAIN: CardDef =
    vellum_card::card("Captain", &[creature(&[Ability::rule_change(&EVERYONES)])]);
static BANNER: CardDef = vellum_card::card(
    "Banner",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&ENCHANT),
            Ability::rule_change(&HOSTS),
        ])],
);
static BLADE: CardDef = vellum_card::card(
    "Blade",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))],
);

static CARDS: CardTable = CardTable::new(&[&PLAIN, &LEGION, &CAPTAIN, &BANNER, &BLADE]);
const DECK: &Decklist = &[
    (6, "Plain"),
    (3, "Legion"),
    (3, "Captain"),
    (3, "Banner"),
    (5, "Blade"),
];

fn game() -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).expect("the test's table");
    Game::with_table(t, 1)
}

/// Puts `player`'s Aura or Equipment named `name` onto the battlefield attached to `host`.
fn attach(g: &mut Game, player: Seat, name: &str, host: Slot) -> Slot {
    let slot = g.put(player, name);
    g.s.board().attach(slot, host);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    slot
}

/// Four creatures of the active player attack.
fn attack(g: &mut Game) -> Vec<Slot> {
    attack_with(g, 4)
}

fn attack_with(g: &mut Game, count: usize) -> Vec<Slot> {
    let attackers: Vec<_> = (0..count).map(|_| g.put(g.attacker, "Plain")).collect();
    g.pass_to_combat();
    for &attacker in &attackers {
        g.pick(DecisionKind::Attacker, Opt::attack(attacker));
    }
    stop_at(g, TurnStep::DeclareAttackers);
    attackers
}

/// How many of `attackers` the creature in `blocker` is let block, declared one at a time in a
/// copy of the game.
fn most_blocked(g: &Game, attackers: &[Slot], blocker: Slot) -> usize {
    let mut s = g.s;
    let mut events = Sink::off();
    s.ask(Pending::DeclareBlockers {
        blocker: None,
        done: PlayerSet::default(),
        most: u8::MAX,
    });
    verify_all_paths(&s, &g.t);
    for (blocked, &attacker) in attackers.iter().enumerate() {
        let offered = options(&combat::block_decision(&s, &g.t, None).unwrap());
        if !offered.contains(&Opt::Block(blocker)) {
            return blocked;
        }
        combat::choose_blocker(&mut s, &g.t, &mut events, Opt::Block(blocker)).unwrap();
        combat::block_attacker(&mut s, &g.t, &mut events, attacker).unwrap();
    }
    attackers.len()
}

/// Each Equipment counts, whoever controls it, and no Aura does, nor Equipment on another creature.
#[test]
fn each_equipment_attached_to_the_blocker_lets_it_block_one_more() {
    for equipped in 0..3 {
        let mut g = game();
        let (me, them) = (g.attacker, g.defender());
        let legion = g.put(them, "Legion");
        let other = g.put(them, "Plain");
        attach(&mut g, them, "Blade", other);
        g.put(them, "Blade");
        for seat in [them, me].into_iter().take(equipped) {
            attach(&mut g, seat, "Blade", legion);
        }
        let attackers = attack(&mut g);
        assert_eq!(most_blocked(&g, &attackers, legion), 1 + equipped);
        assert_eq!(most_blocked(&g, &attackers, other), 1);
    }
}

/// The number is the one there is as blockers are declared, not as the attack began.
#[test]
fn equipment_that_leaves_before_blocks_is_not_counted() {
    let mut g = game();
    let them = g.defender();
    let legion = g.put(them, "Legion");
    let blades = [
        attach(&mut g, them, "Blade", legion),
        attach(&mut g, them, "Blade", legion),
    ];
    let attackers = attack(&mut g);
    assert_eq!(most_blocked(&g, &attackers, legion), 3);
    for (blade, most) in blades.into_iter().zip([2, 1]) {
        g.s.move_object(&mut Sink::off(), blade, Zone::Graveyard, Place::Top)
            .unwrap();
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        assert_eq!(most_blocked(&g, &attackers, legion), most);
    }
}

#[test]
fn a_creature_that_lost_its_abilities_blocks_one_attacker_however_equipped() {
    let mut g = game();
    let them = g.defender();
    let legion = g.put(them, "Legion");
    attach(&mut g, them, "Blade", legion);
    let attackers = attack(&mut g);
    assert_eq!(most_blocked(&g, &attackers, legion), 2);
    let (card, _) = g.s.copiable(legion).record(&g.t);
    let effect = Continuous::Layer(
        g.s.permanent_at(legion).unwrap(),
        LayerChange::LoseAllAbilities,
    );
    g.s.start_effect(card, effect, Duration::Indefinite)
        .unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert_eq!(most_blocked(&g, &attackers, legion), 1);
}

/// "You" is the controller of the Aura, not of the creature it enchants, and two Auras add up.
#[test]
fn an_aura_counts_for_its_own_controller() {
    let mut g = game();
    let (me, them) = (g.attacker, g.defender());
    let host = g.put(them, "Plain");
    attach(&mut g, them, "Banner", host);
    let attackers = attack(&mut g);
    assert_eq!(most_blocked(&g, &attackers, host), 2);
    attach(&mut g, them, "Banner", host);
    assert_eq!(most_blocked(&g, &attackers, host), 3);

    let mut g = game();
    let host = g.put(them, "Plain");
    attach(&mut g, me, "Banner", host);
    let attackers = attack_with(&mut g, 3);
    // Its controller has three creatures, and the blocker's controller has one, which would let it
    // block two. A fourth block would not fit in the small layout.
    assert_eq!(most_blocked(&g, &attackers, host), 3);
}

/// The Equipment is counted on the permanent with the ability, not on each blocker, and two of
/// those permanents add up.
#[test]
fn a_group_blocks_more_for_what_is_attached_to_the_permanent_that_says_so() {
    let mut g = game();
    let them = g.defender();
    let captains = [g.put(them, "Captain"), g.put(them, "Captain")];
    let plain = g.put(them, "Plain");
    attach(&mut g, them, "Blade", plain);
    let attackers = attack(&mut g);
    assert_eq!(most_blocked(&g, &attackers, plain), 1);
    for (captain, most) in captains.into_iter().zip([2, 3]) {
        attach(&mut g, them, "Blade", captain);
        for blocker in [plain, captains[0], captains[1]] {
            assert_eq!(most_blocked(&g, &attackers, blocker), most);
        }
    }
}
