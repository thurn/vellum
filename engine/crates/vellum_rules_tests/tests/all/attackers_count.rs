//! Attack triggers that count the creatures declared as attackers: battalion ("this creature
//! and at least two other creatures attack"), "whenever equipped creature and at least one other
//! creature attack", "whenever you attack with three or more creatures", and For Mirrodin!, which
//! makes the Rebel an Equipment such as Glimmer Lens starts on. Each is shown with test cards in
//! real combats.

use vellum_card::effect::build::{
    create_attacking_tokens, create_tokens, creature, defending_player, draw, gain_life, modify,
    sequence, this, those, you,
};
use vellum_card::phrases::battalion;
use vellum_card::{Amount, Declared, Duration, Effect, Modification, Subtype, Subtypes};

use super::LAND;
use super::attack_keywords::Game;
use crate::Other as _;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{Ability, CardDef, Face, Players, Subject, Trigger, Types};
use crate::facade::continuous;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Event, Reason};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Decklist};

/// A creature card of the test pool. A macro, since a `const fn` cannot make the static slice of
/// faces from its arguments.
macro_rules! creature_card {
    ($name:expr, $power:expr, $toughness:expr, $abilities:expr, $tokens:expr $(,)?) => {
        CardDef {
            name: $name,
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face {
                types: Types::CREATURE,
                power: Some($power),
                toughness: Some($toughness),
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
            tokens: $tokens,
        }
    };
}

/// Boros Elite's shape: "Battalion — Whenever this creature and at least two other creatures
/// attack, this creature gets +2/+2 until end of turn."
static ELITE: CardDef = creature_card!("Test Elite", 1, 1, &[battalion(&PUMP)], &[],);
static PUMP: Effect = modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn);

/// Armasaur Guide's shape, with a life gain for the counter: "Whenever you attack with three or
/// more creatures, you gain 1 life."
static GUIDE: CardDef = creature_card!(
    "Test Guide",
    4,
    4,
    &[Ability::triggered(&THREE_OR_MORE).effect(&GAIN)],
    &[],
);
static THREE_OR_MORE: Trigger =
    Trigger::attack_with(Players::You, creature(), Declared::at_least(3));
static GAIN: Effect = gain_life(Players::You, 1);

/// Glimmer Lens's shape: For Mirrodin! and "Whenever equipped creature and at least one other
/// creature attack, draw a card."
static LENS: CardDef = CardDef {
    name: "Test Lens",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::triggered(&Trigger::ENTERS).effect(&FOR_MIRRODIN),
            Ability::triggered(&EQUIPPED_AND_ONE).effect(&DRAW),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .subtypes(Subtypes::of(&[Subtype::Equipment]))],
    tokens: &[&REBEL],
};
static FOR_MIRRODIN_STEPS: [Effect; 2] = [
    create_tokens(you(), &REBEL, 1),
    Effect::Attach {
        objects: this(),
        to: those(),
    },
];
static FOR_MIRRODIN: Effect = sequence(&FOR_MIRRODIN_STEPS);
static EQUIPPED_AND_ONE: Trigger =
    Trigger::attacks_with(Subject::AttachedTo, Declared::at_least(2), Players::You);
static DRAW: Effect = draw(Players::You, 1);
static REBEL: CardDef = creature_card!("Test Rebel", 2, 2, &[], &[]);

/// Hero of Bladehold's attack trigger alone: "Whenever this creature attacks, create two 1/1
/// Soldier creature tokens that are tapped and attacking."
static HERO: CardDef = creature_card!(
    "Test Hero",
    3,
    4,
    &[Ability::triggered(&Trigger::ATTACKS).effect(&SOLDIERS)],
    &[&SOLDIER],
);
static SOLDIERS: Effect = create_attacking_tokens(Players::You, &SOLDIER, 2, defending_player());
static SOLDIER: CardDef = creature_card!("Test Soldier", 1, 1, &[], &[]);
/// Custodi Soulcaller's count with a life gain for its return: "Whenever this creature attacks, you
/// gain life equal to the number of players you attacked this combat."
static CALLER: CardDef = creature_card!(
    "Test Caller",
    1,
    2,
    &[
        Ability::MELEE,
        Ability::triggered(&Trigger::ATTACKS).effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::PlayersAttacked,
        }),
    ],
    &[],
);
static BEAR: CardDef = creature_card!("Test Bear", 2, 2, &[], &[]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &ELITE, &GUIDE, &LENS, &REBEL, &HERO, &SOLDIER, &CALLER, &BEAR,
]);

const DECK: &Decklist = &[
    (30, LAND.name),
    (4, ELITE.name),
    (4, GUIDE.name),
    (4, LENS.name),
    (4, HERO.name),
    (4, CALLER.name),
    (10, BEAR.name),
];

fn game() -> Game {
    Game::of(&CARDS, DECK)
}

/// Puts a Test Lens of the starting player's onto the battlefield as an effect would, so that
/// For Mirrodin! triggers, and resolves it. Returns the Lens and the Rebel it is attached to.
fn lens_enters(g: &mut Game) -> (Slot, Slot) {
    let me = g.me;
    let cards = g.s.zone(ZoneKey::Of(me, Zone::Library)) | g.s.zone(ZoneKey::Of(me, Zone::Hand));
    let lens = crate::fixture_slots(cards)
        .find(|&slot| g.s.definition_name(&g.t, slot) == LENS.name)
        .unwrap();
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        lens,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    assert_eq!(g.s.triggers().len(), 1, "For Mirrodin! triggers");
    g.resolve(None);
    let rebel =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| g.s.definition_name(&g.t, slot) == REBEL.name)
            .expect("a Rebel was created");
    assert_eq!(g.s.object(lens).attached_to(), Some(rebel));
    (lens, rebel)
}

fn hand(g: &Game) -> u32 {
    g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count()
}

#[test]
fn battalion_triggers_with_two_other_attackers_and_not_one() {
    let mut g = game();
    let me = g.me;
    let elite = g.put(me, ELITE.name);
    let bears = [g.put(me, BEAR.name), g.put(me, BEAR.name)];
    assert_eq!(g.attack(&[elite, bears[0]]), 0);

    let mut g = game();
    let elite = g.put(me, ELITE.name);
    let bears = [g.put(me, BEAR.name), g.put(me, BEAR.name)];
    assert_eq!(g.attack(&[elite, bears[0], bears[1]]), 1);
    g.resolve(None);
    assert_eq!(g.pt(elite), (3, 3));
}

/// Battalion's count is part of its trigger event, not an intervening "if" clause: a creature
/// removed from combat after the declaration leaves the ability to resolve.
#[test]
fn an_attacker_removed_from_combat_after_the_trigger_does_not_stop_it() {
    let mut g = game();
    let me = g.me;
    let elite = g.put(me, ELITE.name);
    let bears = [g.put(me, BEAR.name), g.put(me, BEAR.name)];
    assert_eq!(g.attack(&[elite, bears[0], bears[1]]), 1);
    let left = g.s.permanent_at(bears[0]).unwrap();
    g.s.remove_from_combat(left);
    g.resolve(None);
    assert_eq!(g.pt(elite), (3, 3));
}

/// By [CR 508.4] the Soldiers are put onto the battlefield attacking, never declared, so with the
/// Elite and the Hero declared only two creatures attack and battalion does not trigger.
///
/// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
#[test]
fn a_token_put_onto_the_battlefield_attacking_is_not_counted() {
    let mut g = game();
    let me = g.me;
    let elite = g.put(me, ELITE.name);
    let hero = g.put(me, HERO.name);
    assert_eq!(g.attack(&[elite, hero]), 1, "the Hero's trigger alone");
    g.resolve(None);
    assert!(g.s.triggers().is_empty(), "the Soldiers trigger nothing");
    assert_eq!(g.pt(elite), (1, 1));
}

/// "Whenever you attack with three or more creatures" counts the attacking player's creatures:
/// an opponent's Guide never triggers on my attack, and mine triggers on three and not on two.
#[test]
fn attack_with_three_or_more_counts_only_the_controllers_attackers() {
    let mut g = game();
    let (me, them) = (g.me, g.me.other());
    g.put(them, GUIDE.name);
    let bears = [
        g.put(me, BEAR.name),
        g.put(me, BEAR.name),
        g.put(me, BEAR.name),
    ];
    assert_eq!(g.attack(&bears), 0);

    let mut g = game();
    let guide = g.put(me, GUIDE.name);
    let bear = g.put(me, BEAR.name);
    assert_eq!(g.attack(&[guide, bear]), 0);

    let mut g = game();
    let guide = g.put(me, GUIDE.name);
    let bears = [g.put(me, BEAR.name), g.put(me, BEAR.name)];
    let life = g.s.player(me).life();
    assert_eq!(g.attack(&[guide, bears[0], bears[1]]), 1);
    g.resolve(None);
    assert_eq!(g.s.player(me).life(), life + 1);
}

/// Each declaration of attackers is matched on its own, so a second combat phase in which three
/// creatures attack triggers battalion again.
#[test]
fn two_declarations_in_two_combats_trigger_twice() {
    let mut g = game();
    let me = g.me;
    let elite = g.put(me, ELITE.name);
    let bears = [g.put(me, BEAR.name), g.put(me, BEAR.name)];
    let mut attackers = Bitboard::single(elite);
    attackers.insert(bears[0]);
    attackers.insert(bears[1]);
    let declaration = Event::Attack {
        player: me,
        attackers,
    };
    for combat in 1..=2 {
        event::settle(&mut g.s, &g.t, &mut g.x.events, declaration).unwrap();
        assert_eq!(g.s.triggers().len(), 1);
        g.resolve(None);
        assert_eq!(g.pt(elite), (1 + 2 * combat, 1 + 2 * combat));
    }
}

/// For Mirrodin! creates a 2/2 Rebel and attaches the Equipment to it, and the Rebel attacking
/// with another creature draws a card; the Rebel attacking alone draws nothing.
#[test]
fn for_mirrodin_equips_a_rebel_that_draws_when_it_attacks_with_another() {
    let mut g = game();
    let me = g.me;
    let (_, rebel) = lens_enters(&mut g);
    g.s.board().set_sick(rebel, false);
    let bear = g.put(me, BEAR.name);
    let cards = hand(&g);
    assert_eq!(g.attack(&[rebel, bear]), 1);
    g.resolve(None);
    assert_eq!(hand(&g), cards + 1);

    let mut g = game();
    let (_, rebel) = lens_enters(&mut g);
    g.s.board().set_sick(rebel, false);
    g.put(me, BEAR.name);
    assert_eq!(g.attack(&[rebel]), 0, "the Rebel attacks alone");
}

/// The trigger follows the Equipment: moved to another creature before attackers are declared,
/// it triggers when that creature attacks with another, and not when the Rebel does.
#[test]
fn an_equipment_moved_before_attacks_follows_its_new_host() {
    let mut g = game();
    let me = g.me;
    let (lens, rebel) = lens_enters(&mut g);
    g.s.board().set_sick(rebel, false);
    let bears = [g.put(me, BEAR.name), g.put(me, BEAR.name)];
    g.s.board().attach(lens, bears[0]);
    assert_eq!(
        g.attack(&[rebel, bears[1]]),
        0,
        "the Rebel is no longer equipped"
    );

    let mut g = game();
    let (lens, rebel) = lens_enters(&mut g);
    g.s.board().set_sick(rebel, false);
    let bears = [g.put(me, BEAR.name), g.put(me, BEAR.name)];
    g.s.board().attach(lens, bears[0]);
    let cards = hand(&g);
    assert_eq!(g.attack(&[bears[0], rebel]), 1);
    g.resolve(None);
    assert_eq!(hand(&g), cards + 1);
}

/// An attack trigger that is not melee counts the players attacked too: one, however many creatures
/// attack them, and still one when the creature has left the battlefield before it resolves.
#[test]
fn an_attack_trigger_counts_the_players_attacked() {
    for leaves in [false, true] {
        let mut g = game();
        let me = g.me;
        let caller = g.put(me, CALLER.name);
        let bear = g.put(me, BEAR.name);
        let life = g.s.player(me).life();
        assert_eq!(g.attack(&[caller, bear]), 2, "melee and the count");
        if leaves {
            event::move_one(
                &mut g.s,
                &g.t,
                &mut g.x.events,
                caller,
                Zone::Graveyard,
                Reason::Effect,
            )
            .unwrap();
        }
        g.resolve(None);
        assert_eq!(g.s.player(me).life(), life + 1);
        if !leaves {
            assert_eq!(g.pt(caller), (2, 3), "melee counts the same player");
        }
    }
}
