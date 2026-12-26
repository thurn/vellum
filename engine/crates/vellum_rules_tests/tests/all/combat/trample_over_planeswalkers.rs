//! Trample over planeswalkers ([CR 702.19c]) with test-only creatures: "after lethal damage is
//! assigned to all blocking creatures and damage at least equal to the loyalty of the planeswalker
//! the creature is attacking is assigned to that planeswalker, further excess damage may be
//! assigned as the attacking creature’s controller chooses among those blocking creatures, that
//! planeswalker, and that planeswalker’s controller."
//!
//! [CR 702.19c]: https://yawgatog.com/resources/magic-rules/#R70219c

use vellum_card::{Amount, LayerSpec, Modification};
use vellum_kernel::format::Format;

use super::{Game, stop_at};
use crate::facade::card::{Ability, CardDef, Face, Keywords, Objects, Types};
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt, TurnStep};

/// A creature card with no abilities but keywords.
macro_rules! creature {
    ($name:ident, $text:literal, $power:literal / $toughness:literal, $keywords:expr) => {
        static $name: CardDef = CardDef {
            name: $text,
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face {
                types: Types::CREATURE,
                power: Some($power),
                toughness: Some($toughness),
                keywords: $keywords,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
            tokens: &[],
        };
    };
}

creature!(HYDRA, "Hydra", 7 / 7, Keywords::TRAMPLE_OVER_PLANESWALKERS);
creature!(
    VIPER,
    "Viper",
    7 / 7,
    Keywords::TRAMPLE_OVER_PLANESWALKERS.union(Keywords::DEATHTOUCH)
);
creature!(TRAMPLER, "Trampler", 7 / 7, Keywords::TRAMPLE);
creature!(CUB, "Cub", 2 / 2, Keywords::NONE);
creature!(WALL, "Wall", 3 / 3, Keywords::NONE);
creature!(BANDER, "Bander", 1 / 1, Keywords::BANDING);

static SAGE: CardDef = CardDef {
    name: "Sage",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A planeswalker with loyalty 2 that is a 1/5 creature too.
static AVATAR: CardDef = CardDef {
    name: "Avatar",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(2),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(5)),
            ],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &HYDRA, &VIPER, &TRAMPLER, &CUB, &WALL, &SAGE, &AVATAR, &BANDER,
]);
const DECK: &Decklist = &[
    (4, "Hydra"),
    (4, "Viper"),
    (4, "Trampler"),
    (8, "Cub"),
    (4, "Bander"),
    (12, "Wall"),
    (4, "Sage"),
    (4, "Avatar"),
];

fn game() -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    Game::with_table(t, 3)
}

/// Declares each of `attackers`, in battlefield order, as attacking `walker`.
fn attack(g: &mut Game, attackers: &[Slot], walker: Slot) {
    g.pass_to_combat();
    for &attacker in attackers {
        g.pick(DecisionKind::Attacker, Opt::attack(attacker));
        g.pick(DecisionKind::AttackTarget, Opt::Defender(Some(walker)));
    }
}

/// The loyalty of the planeswalker in `walker`, 0 once it has left.
fn loyalty(g: &Game, walker: Slot) -> u8 {
    if g.on_battlefield(walker) {
        g.s.counters_of(walker, CounterKind::Loyalty)
    } else {
        0
    }
}

#[test]
fn damage_past_its_loyalty_goes_to_the_planeswalkers_controller() {
    for (name, lost) in [("Hydra", 3), ("Viper", 3), ("Trampler", 0)] {
        let mut g = game();
        let (a, d) = (g.attacker, g.defender());
        let attacker = g.put(a, name);
        let sage = g.put(d, "Sage");
        attack(&mut g, &[attacker], sage);
        g.finish_combat();
        assert_eq!((loyalty(&g, sage), g.life(d)), (0, 20 - lost), "{name}");
    }
}

/// Thrasta's ruling: with a planeswalker of 2 loyalty and a 3/3 blocker, "you could have Thrasta
/// assign 3 combat damage to the blocking creature, 2 combat damage to the planeswalker, and 2
/// combat damage to the defending player."
#[test]
fn blockers_take_lethal_damage_first_and_the_planeswalker_its_loyalty() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let hydra = g.put(a, "Hydra");
    let sage = g.put(d, "Sage");
    let wall = g.put(d, "Wall");
    (g.s.board().set_counters(sage, CounterKind::Loyalty, 2)).unwrap();
    attack(&mut g, &[hydra], sage);
    g.pick(DecisionKind::Blocker, Opt::Block(wall));
    g.finish_combat();
    assert!(!g.on_battlefield(wall) && !g.on_battlefield(sage));
    assert_eq!(g.life(d), 18);
}

/// Thrasta's ruling: "if Thrasta and a 2/2 Bear Cub are attacking a planeswalker with seven
/// loyalty counters on it (and are unblocked), Thrasta can assign 5 damage to the defending
/// planeswalker and 2 damage to the defending player."
#[test]
fn damage_from_other_attackers_counts_towards_the_loyalty() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let hydra = g.put(a, "Hydra");
    let cub = g.put(a, "Cub");
    let sage = g.put(d, "Sage");
    (g.s.board().set_counters(sage, CounterKind::Loyalty, 7)).unwrap();
    attack(&mut g, &[hydra, cub], sage);
    g.finish_combat();
    assert_eq!((loyalty(&g, sage), g.life(d)), (0, 18));
}

#[test]
fn two_of_them_send_the_excess_of_their_damage_together() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let hydras = [g.put(a, "Hydra"), g.put(a, "Hydra")];
    let sage = g.put(d, "Sage");
    attack(&mut g, &hydras, sage);
    g.finish_combat();
    assert_eq!((loyalty(&g, sage), g.life(d)), (0, 10));
}

/// Thrasta's rulings: a planeswalker that is also a creature takes no more than its loyalty as
/// what is attacked, and as the blocker too "equal to its toughness or the number of loyalty
/// counters it has, whichever is greater."
#[test]
fn a_planeswalker_that_is_a_creature_needs_its_toughness_only_as_a_blocker() {
    for (blocks, lost) in [(false, 5), (true, 2)] {
        let mut g = game();
        let (a, d) = (g.attacker, g.defender());
        let hydra = g.put(a, "Hydra");
        let avatar = g.put(d, "Avatar");
        attack(&mut g, &[hydra], avatar);
        let answer = if blocks {
            Opt::Block(avatar)
        } else {
            Opt::Done
        };
        g.pick(DecisionKind::Blocker, answer);
        g.finish_combat();
        assert_eq!(g.life(d), 20 - lost, "blocks: {blocks}");
        assert!(!g.on_battlefield(avatar));
    }
}

/// [CR 702.19e](https://yawgatog.com/resources/magic-rules/#R70219e): "if there are no blocking
/// creatures when damage is assigned, all its damage is assigned to the defending player." Plain
/// trample assigns none (see CR 702.19f).
#[test]
fn once_the_planeswalker_has_left_combat_the_damage_goes_to_its_controller() {
    for (name, lost) in [("Hydra", 7), ("Trampler", 0)] {
        let mut g = game();
        let (a, d) = (g.attacker, g.defender());
        let attacker = g.put(a, name);
        let sage = g.put(d, "Sage");
        attack(&mut g, &[attacker], sage);
        stop_at(&mut g, TurnStep::DeclareAttackers);
        g.s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            sage,
            Zone::Graveyard,
            Place::Top,
        )
        .unwrap();
        // It attacks no player all the same.
        assert_eq!(g.s.defending_player(attacker), None);
        g.finish_combat();
        assert_eq!(g.life(d), 20 - lost, "{name}");
    }
}

/// A creature with banding anywhere in the combat has every assignment made in exact amounts.
#[test]
fn exact_amounts_spill_over_the_planeswalker_too() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let hydra = g.put(a, "Hydra");
    let cub = g.put(a, "Cub");
    let sage = g.put(d, "Sage");
    let bander = g.put(d, "Bander");
    attack(&mut g, &[hydra, cub], sage);
    g.pick(DecisionKind::Blocker, Opt::Block(bander));
    g.pick_object(DecisionKind::BlockTarget, cub);
    g.finish_combat();
    assert_eq!((loyalty(&g, sage), g.life(d)), (0, 17));
}

/// The defending player assigns the damage of a creature that one with banding blocks (see
/// CR 702.22j), and puts none on themselves.
#[test]
fn the_defending_player_leaves_the_excess_on_the_planeswalker() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let hydra = g.put(a, "Hydra");
    let sage = g.put(d, "Sage");
    let bander = g.put(d, "Bander");
    attack(&mut g, &[hydra], sage);
    g.pick(DecisionKind::Blocker, Opt::Block(bander));
    g.pick(DecisionKind::DamageDivision, Opt::Number(1));
    g.finish_combat();
    assert_eq!((loyalty(&g, sage), g.life(d)), (0, 20));
}
