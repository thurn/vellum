//! "Deals 1 damage to the player or planeswalker it's attacking"
//! ([`Recipients::AttackedBy`], CR 508.1b) with test-only cards: what a creature attacks is read as
//! the ability resolves, and once the creature has left combat it is what the creature last
//! attacked (CR 608.2h).

use vellum_card::effect::build::{destroy, target};
use vellum_card::{Amount, CounterKind, Effect, Objects, Recipients, TargetSpec, Trigger};
use vellum_kernel::format::Format;

use super::Game;
use crate::facade::card::{Ability, CardDef, Castings, Face, FaceIx, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt};

const HIT: Effect = Effect::DealDamage {
    to: Recipients::AttackedBy(Objects::This),
    amount: Amount::Fixed(1),
};

/// A 0/4 creature, whose combat damage changes no life total and no loyalty.
macro_rules! creature {
    ($name:literal, $abilities:expr) => {
        vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::CREATURE,
                power: Some(0),
                toughness: Some(4),
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        )
    };
}

/// "Whenever this creature attacks, it deals 1 damage to the player or planeswalker it's
/// attacking."
static RAIDER: CardDef = creature!(
    "Raider",
    &[Ability::triggered(&Trigger::ATTACKS).effect(&HIT)]
);
/// "Whenever this creature becomes blocked, it deals 1 damage to the player or planeswalker it's
/// attacking."
static ROUSTER: CardDef = creature!(
    "Rouster",
    &[Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&HIT)]
);
static BEAR: CardDef = creature!("Bear", &[]);
static WALKER: CardDef = vellum_card::definition::card(
    "Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(5),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Destroy target permanent", an instant for no mana.
static DOOM: CardDef = vellum_card::definition::card(
    "Doom",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::permanent(Filter::Any)])
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&RAIDER, &ROUSTER, &BEAR, &WALKER, &DOOM, &crate::LAND]);

const DECK: &Decklist = &[
    (2, "Raider"),
    (1, "Rouster"),
    (1, "Bear"),
    (1, "Walker"),
    (2, "Doom"),
    (33, "Test Land"),
];

/// A game in which every Doom is on the bottom of its library, so that nobody has a spell to cast before the attack.
fn game() -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut g = Game::with_table(t, 3);
    for player in [g.attacker, g.defender()] {
        for doom in g.cards(player, "Doom") {
            (g.s.move_object(&mut Sink::off(), doom, Zone::Library, Place::Bottom)).unwrap();
        }
    }
    g
}

/// A game in which `attacker` of the active player attacks the other player's Walker, or that player
/// if `at_player`, with the ability of an attack trigger waiting. The defending player has a Bear.
struct Attack {
    g: Game,
    attacker: Slot,
    walker: Slot,
    bear: Slot,
}

impl Attack {
    fn by(attacker: &str, at_player: bool) -> Attack {
        let mut g = game();
        let (a, d) = (g.attacker, g.defender());
        let attacker = g.put(a, attacker);
        let walker = g.put(d, "Walker");
        let bear = g.put(d, "Bear");
        g.pass_to_combat();
        g.pick(DecisionKind::Attacker, Opt::attack(attacker));
        let target = (!at_player).then_some(walker);
        g.pick(DecisionKind::AttackTarget, Opt::Defender(target));
        Attack {
            g,
            attacker,
            walker,
            bear,
        }
    }

    /// The active player destroys each of `doomed` in response to the waiting ability.
    fn destroying(mut self, doomed: &[Slot]) -> Attack {
        let g = &mut self.g;
        let cards = g.cards(g.attacker, "Doom");
        for &doom in &cards[..doomed.len()] {
            let mut sink = Sink::off();
            (g.s.move_object(&mut sink, doom, Zone::Hand, Place::Top)).unwrap();
        }
        for (&doom, &at) in cards.iter().zip(doomed) {
            g.pick(
                DecisionKind::Priority,
                Opt::Cast {
                    slot: doom,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE,
                },
            );
            if g.decide().kind == DecisionKind::Target {
                g.pick_object(DecisionKind::Target, at);
            }
            while g.s.object(doom).zone() == Zone::Stack {
                g.pick(DecisionKind::Priority, Opt::Pass);
            }
            assert!(!g.on_battlefield(at));
        }
        self
    }

    /// The defending player's life and the Walker's loyalty once the ability has resolved, with no
    /// further block. The creatures' power is 0, so the damage of the ability is all there is.
    fn ends_with(mut self) -> (i16, u8) {
        loop {
            let asked = self.g.decide().kind;
            if asked == DecisionKind::Blocker {
                self.g.pick(DecisionKind::Blocker, Opt::Done);
            } else if self.g.s.stack().is_empty() {
                break;
            } else {
                self.g.pick(DecisionKind::Priority, Opt::Pass);
            }
        }
        let life = self.g.life(self.g.defender());
        let loyalty = self.g.s.counters_of(self.walker, CounterKind::Loyalty);
        (life, loyalty)
    }
}

#[test]
fn the_attacked_player_or_planeswalker_is_dealt_the_damage() {
    assert_eq!(Attack::by("Raider", true).ends_with(), (19, 5));
    assert_eq!(Attack::by("Raider", false).ends_with(), (20, 4));
}

#[test]
fn an_attacker_that_died_still_names_whom_it_attacked() {
    let at_player = Attack::by("Raider", true);
    let attacker = at_player.attacker;
    assert_eq!(at_player.destroying(&[attacker]).ends_with(), (19, 5));
    let at_walker = Attack::by("Raider", false);
    let attacker = at_walker.attacker;
    assert_eq!(at_walker.destroying(&[attacker]).ends_with(), (20, 4));
}

/// The planeswalker is gone, so nobody is attacked (CR 506.4c), and its controller is not dealt
/// the damage in its place, whether or not the attacker has left too.
#[test]
fn damage_to_a_planeswalker_that_left_is_dealt_to_nobody() {
    let attack = Attack::by("Raider", false);
    let walker = attack.walker;
    assert_eq!(attack.destroying(&[walker]).ends_with().0, 20);
    let attack = Attack::by("Raider", false);
    let both = [attack.walker, attack.attacker];
    assert_eq!(attack.destroying(&both).ends_with().0, 20);
}

#[test]
fn a_creature_that_becomes_blocked_names_what_it_attacks() {
    for (at_player, after) in [(true, (19, 5)), (false, (20, 4))] {
        let mut attack = Attack::by("Rouster", at_player);
        let bear = attack.bear;
        attack.g.pick(DecisionKind::Blocker, Opt::Block(bear));
        assert_eq!(attack.ends_with(), after);
    }
}

/// Two like creatures attack one planeswalker, so their triggers are alike and nobody is asked for
/// their order.
#[test]
fn like_attackers_of_one_planeswalker_ask_for_no_order() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let raiders = [g.put(a, "Raider"), g.put(a, "Raider")];
    let walker = g.put(d, "Walker");
    g.pass_to_combat();
    for raider in raiders {
        g.pick(DecisionKind::Attacker, Opt::attack(raider));
        g.pick(DecisionKind::AttackTarget, Opt::Defender(Some(walker)));
    }
    assert_ne!(g.decide().kind, DecisionKind::TriggerOrder);
    g.finish_combat();
    assert_eq!(g.s.counters_of(walker, CounterKind::Loyalty), 3);
}
