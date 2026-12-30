//! What an Aura that enchants a player says of that player: "If a source would deal damage to
//! enchanted player, it deals double that damage to that player instead", as Curse of Bloodletting
//! does, and "Enchanted player can't cast more than one spell each turn", as Curse of Exhaustion
//! does. "Enchanted player" is whoever the Aura is attached to (see CR 303.4b), whoever controls it.

use vellum_card::prelude::{
    Ability, CardDef, DamageMatch, Face, Filter, Governed, ManaCost, Players, Recipients,
    RuleChange, Subtype, Subtypes, TargetSpec, Trigger, Types, When, card, damage_times, gain_life,
    you,
};

use vellum_card::prelude::{
    Cost, Prompt, Purpose, TargetKind, attach, choose_any_number, permanents, sequence, target,
    those,
};
use vellum_card::{ObjectAbility, Subject, TriggerEvent};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

static TO_ENCHANTED_PLAYER: DamageMatch = DamageMatch {
    to: Some(Recipients::Players(Players::Enchanted)),
    ..DamageMatch::ANY
};

const CURSE: Face = Face::EMPTY
    .cost(ManaCost::NONE)
    .types(Types::ENCHANTMENT)
    .subtypes(Subtypes::of(&[Subtype::Aura]));

static DOUBLES: CardDef = card(
    "Test Doubling Curse",
    &[CURSE.abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::replacing(&damage_times(&TO_ENCHANTED_PLAYER, 2)),
    ])],
);

static CAPS: CardDef = card(
    "Test Capping Curse",
    &[CURSE.abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::rule_change(&RuleChange {
            players: Players::Enchanted,
            what: Governed::SpellCap {
                spells: Filter::Any,
                limit: 1,
            },
            when: When::Never,
        }),
    ])],
);

/// "Whenever enchanted player draws a card, you gain 1 life."
static HEARS_DRAWS: CardDef = card(
    "Test Drawing Curse",
    &[CURSE.abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::draws(Players::Enchanted)).effect(&gain_life(you(), 1)),
    ])],
);

/// "Whenever a creature attacks enchanted player, you gain 1 life."
static HEARS_ATTACKS: CardDef = card(
    "Test Attacked Curse",
    &[CURSE.abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&const { ATTACKS_ENCHANTED }).effect(&gain_life(you(), 1)),
    ])],
);
const ATTACKS_ENCHANTED: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(Filter::Types(Types::CREATURE)),
)
.attacking(Players::Enchanted);

/// "Attach any number of Auras you control to target permanent or player."
static MOVER: CardDef = card(
    "Test Mover",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::one(TargetKind::PermanentOrPlayer, Filter::Any))
            .effect(&sequence(&[
                choose_any_number(
                    you(),
                    permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::Whose(&Players::You),
                    ])),
                    Prompt::new(Purpose::AttachEach),
                ),
                attach(those(), target()),
            ]))])],
);

/// Several Auras go to a player target together (see CR 303.4, CR 701.3a).
#[test]
fn several_auras_move_to_a_target_player() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let curses = [enchant(&mut g, &DOUBLES, me), enchant(&mut g, &CAPS, me)];
    let mover = g.give(me, MOVER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: mover,
        ability: ObjectAbility::own(0),
    });
    g.pick(Opt::Player(them));
    g.pass_both();
    for curse in curses {
        let d = g.current();
        let choice = (0..d.len())
            .map(Choice::at)
            .find(|&c| d.candidates.option(c) == Some(Opt::Object(curse)))
            .unwrap_or_else(|| panic!("the Aura is not offered in {d:?}"));
        g.choose(choice);
    }
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    for curse in curses {
        assert_eq!(g.s.object(curse).enchanted_player(), Some(them));
    }
}

static BEAR: CardDef = card(
    "Test Free Bear",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static SPARK: CardDef = card(
    "Test Spark",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DOUBLES,
    &CAPS,
    &HEARS_DRAWS,
    &HEARS_ATTACKS,
    &MOVER,
    &BEAR,
    &SPARK,
]);

const DECK: &Decklist = &[
    (19, LAND.name),
    (3, DOUBLES.name),
    (2, CAPS.name),
    (2, HEARS_DRAWS.name),
    (3, HEARS_ATTACKS.name),
    (1, MOVER.name),
    (4, BEAR.name),
    (4, SPARK.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The active player casts `curse` on `player`, and it resolves.
fn enchant(g: &mut Game, curse: &CardDef, player: Seat) -> Slot {
    let caster = g.s.turn().active();
    let slot = g.give(caster, curse.name, Zone::Hand);
    g.pick(cast(slot));
    g.pick(Opt::Player(player));
    g.pass_both();
    assert_eq!(g.s.object(slot).enchanted_player(), Some(player));
    slot
}

/// How much `amount` damage from `source` to `to` outside combat comes to.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) -> u8 {
    let source = g.s.object_ref(source);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

/// `player` casts a free instant, which resolves.
fn spark(g: &mut Game, player: Seat) {
    let slot = g.give(player, SPARK.name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
}

#[test]
fn damage_to_the_enchanted_player_alone_is_doubled() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    let curse = enchant(&mut g, &DOUBLES, them);
    // Whoever controls the source.
    assert_eq!(deal(&mut g, mine, Recipient::Player(them), 3), 6);
    assert_eq!(deal(&mut g, theirs, Recipient::Player(them), 1), 2);
    // Neither the Aura's controller nor the enchanted player's permanents.
    assert_eq!(deal(&mut g, theirs, Recipient::Player(me), 3), 3);
    let bear = Recipient::Permanent(g.s.object_ref(theirs));
    assert_eq!(deal(&mut g, mine, bear, 1), 1);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        curse,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    assert_eq!(deal(&mut g, mine, Recipient::Player(them), 3), 3);
}

/// See CR 616.1: each of the two applies in turn, so together they quadruple.
#[test]
fn two_curses_on_one_player_quadruple_damage() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    enchant(&mut g, &DOUBLES, them);
    enchant(&mut g, &DOUBLES, them);
    enchant(&mut g, &DOUBLES, me);
    assert_eq!(deal(&mut g, bear, Recipient::Player(them), 2), 8);
    assert_eq!(deal(&mut g, bear, Recipient::Player(me), 2), 4);
}

#[test]
fn the_enchanted_player_alone_casts_one_spell_each_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    enchant(&mut g, &CAPS, them);
    // The Aura's controller goes on casting spells.
    spark(&mut g, me);
    spark(&mut g, me);
    g.main(them);
    let (first, second) = (
        g.give(them, SPARK.name, Zone::Hand),
        g.give(them, BEAR.name, Zone::Hand),
    );
    assert!(g.offers_cast(first) && g.offers_cast(second));
    g.pick(cast(first));
    g.pass_both();
    assert!(!g.offers_cast(second));
}

/// A spell cast earlier in the turn counts, though the Aura was not on the battlefield then.
#[test]
fn a_spell_cast_before_the_aura_entered_counts() {
    let mut g = game();
    let me = g.me;
    spark(&mut g, me);
    enchant(&mut g, &CAPS, me);
    let next = g.give(me, SPARK.name, Zone::Hand);
    assert!(!g.offers_cast(next));
}

fn draw(g: &mut Game, player: Seat) {
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::zones::drawing::draw(&mut game, player, 1).unwrap();
}

/// Each card the enchanted player draws is heard once, and no card anyone else draws.
#[test]
fn an_aura_hears_each_card_the_enchanted_player_draws() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    enchant(&mut g, &HEARS_DRAWS, them);
    draw(&mut g, me);
    assert_eq!(g.s.triggers().len(), 0);
    draw(&mut g, them);
    draw(&mut g, them);
    assert_eq!(g.s.triggers().len(), 2);
}

/// Each creature that attacks the enchanted player triggers each such Aura once, and an Aura on the
/// attacking player hears nothing (see CR 508.3a).
#[test]
fn an_aura_hears_each_creature_that_attacks_the_enchanted_player() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    enchant(&mut g, &HEARS_ATTACKS, them);
    enchant(&mut g, &HEARS_ATTACKS, them);
    enchant(&mut g, &HEARS_ATTACKS, me);
    for _ in 0..2 {
        g.give(me, BEAR.name, Zone::Battlefield);
    }
    let before = g.s.player(me).life();
    g.at(me, crate::facade::state::TurnStep::BeginningOfCombat);
    for _ in 0..40 {
        let d = g.decide();
        if g.s.turn().step() == crate::facade::state::TurnStep::PostcombatMain {
            break;
        }
        let attack = d
            .candidates
            .options()
            .find(|o| matches!(o, Opt::Attack { .. }));
        match attack {
            Some(attack) => g.pick(attack),
            None => g.choose(crate::facade::Choice(0)),
        }
        if g.s.player(me).life() == before + 4 && g.s.stack().is_empty() {
            break;
        }
    }
    assert_eq!(g.s.player(me).life(), before + 4);
}
