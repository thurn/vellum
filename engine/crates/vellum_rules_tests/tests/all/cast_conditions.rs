//! "Cast this spell only …" must hold before casting begins (see CR 601.3).

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::decision::Refusal;
use crate::facade::engine::refusal;
use crate::facade::observation::Observation;
use crate::facade::state::{AttackTarget, Zone};
use crate::facade::{CardTable, DecisionKind, Profile};
use vellum_card::prelude::*;

const CREATURE: Face = Face::EMPTY
    .cost(mana("{0}"))
    .types(Types::CREATURE)
    .power_toughness(2, 2);
const INSTANT: Face = Face::EMPTY.cost(mana("{0}")).types(Types::INSTANT);

static FIRST: CardDef = card(
    "Test First",
    &[INSTANT.abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
static COUNTER: CardDef = card(
    "Test Counter",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])],
);
static SECOND: CardDef = card(
    "Test Second",
    &[CREATURE.cast_only_if(&Condition::CAST_ANOTHER_SPELL_THIS_TURN)],
);
static FLASH: CardDef = card(
    "Test Flash",
    &[CREATURE
        .keywords(Keywords::FLASH)
        .cast_only_if(&Condition::CAST_ANOTHER_SPELL_THIS_TURN)],
);
static FREE: CardDef = card(
    "Test Free",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(
            &RuleChange::cast_without_paying_as_instant(
                Players::EachPlayer,
                Filter::Types(Types::CREATURE),
                None,
            ),
        )])],
);
static DEFEND: CardDef = card(
    "Test Defend",
    &[INSTANT
        .cast_only_if(&Condition::All(&[
            during(None, TurnPoint::Step(TurnStep::DeclareAttackers)),
            Condition::BeenAttackedThisStep(Players::You),
        ]))
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
static WALKER: CardDef = card(
    "Test Walker",
    &[Face::EMPTY.types(Types::PLANESWALKER).loyalty(4)],
);
static BATTLE: CardDef = card(
    "Test Battle",
    &[Face::EMPTY.types(Types::BATTLE).defense(4)],
);
/// "You may cast creature spells as though they had flash" while you haven't cast one this turn.
static UNTIL_CAST: CardDef = card(
    "Test Until Cast",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(creature()),
            when: When::AsInstant,
        })
        .only_if(&Condition::Not(&Condition::CastSpellThisTurn(
            Players::You,
            &creature(),
        )))])],
);
static PLAIN: CardDef = card("Test Plain", &[CREATURE]);
static LARGER: CardDef = card("Test Larger", &[CREATURE.power_toughness(3, 3)]);
static CARDS: CardTable = CardTable::new(&[
    &UNTIL_CAST,
    &PLAIN,
    &LARGER,
    &LAND,
    &FIRST,
    &COUNTER,
    &SECOND,
    &FLASH,
    &FREE,
    &DEFEND,
    &WALKER,
    &BATTLE,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (20, LAND.name),
            (1, FIRST.name),
            (1, COUNTER.name),
            (1, SECOND.name),
            (1, FLASH.name),
            (1, FREE.name),
            (1, UNTIL_CAST.name),
            (1, PLAIN.name),
            (1, LARGER.name),
            (1, DEFEND.name),
            (1, WALKER.name),
            (1, BATTLE.name),
        ],
        Profile::EXACT,
    )
}

#[test]
fn a_spell_on_the_stack_counts_but_does_not_grant_flash() {
    let mut g = game();
    let first = g.give(g.me, FIRST.name, Zone::Hand);
    let second = g.give(g.me, SECOND.name, Zone::Hand);
    let flash = g.give(g.me, FLASH.name, Zone::Hand);
    assert!(!g.offers_cast(second));
    assert!(!g.offers_cast(flash));
    assert_eq!(
        refusal(Observation::new(&g.s, g.me), &g.t, second),
        Some(Refusal::Timing { by: None })
    );
    g.pick(cast(first));
    assert_eq!(g.s.stack().len(), 1);
    assert!(g.offers_cast(flash));
    assert!(!g.offers_cast(second));
    g.pass_both();
    assert!(g.offers_cast(second));
}

/// The rule change ends as the spell is cast, not at the next event that has the layers run again.
#[test]
fn a_permission_until_a_spell_is_cast_ends_with_the_cast() {
    let mut g = game();
    g.give(g.me, UNTIL_CAST.name, Zone::Battlefield);
    let instant = g.give(g.me, FIRST.name, Zone::Hand);
    let first = g.give(g.me, PLAIN.name, Zone::Hand);
    let second = g.give(g.me, LARGER.name, Zone::Hand);
    g.main(g.them);
    g.s.board().set_priority(g.me);
    g.pick(cast(instant));
    assert!(g.offers_cast(first), "an instant is no creature spell");
    g.pick(cast(first));
    assert!(!g.offers_cast(second));
}

#[test]
fn a_countered_spell_still_counts() {
    let mut g = game();
    let first = g.give(g.me, FIRST.name, Zone::Hand);
    let second = g.give(g.me, SECOND.name, Zone::Hand);
    let counter = g.give(g.them, COUNTER.name, Zone::Hand);
    g.pick(cast(first));
    g.pick(cast(counter));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(first);
    }
    g.pass_both();
    assert_eq!(g.s.object(first).zone(), Zone::Graveyard);
    assert!(g.offers_cast(second));
}

#[test]
fn free_flash_does_not_waive_the_condition_or_count_an_opponents_spell() {
    let mut g = game();
    g.give(g.me, FREE.name, Zone::Battlefield);
    let opposing = g.give(g.them, FIRST.name, Zone::Hand);
    let first = g.give(g.me, FIRST.name, Zone::Hand);
    let second = g.give(g.me, SECOND.name, Zone::Hand);
    g.main(g.them);
    g.pick(cast(opposing));
    g.s.board().set_priority(g.me);
    assert!(!g.offers_cast(second));
    assert_eq!(
        refusal(Observation::new(&g.s, g.me), &g.t, second),
        Some(Refusal::Timing { by: None })
    );
    g.pick(cast(first));
    assert!(g.offers_cast(second));
}

#[test]
fn only_the_defender_can_cast_after_attackers_and_before_blockers() {
    let mut g = game();
    let spell = g.give(g.me, DEFEND.name, Zone::Hand);
    let theirs = g.give(g.them, DEFEND.name, Zone::Hand);
    let creature = g.give(g.them, SECOND.name, Zone::Battlefield);
    let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
    let battle = g.give(g.them, BATTLE.name, Zone::Battlefield);
    g.s.set_protector(battle, g.me).unwrap();
    g.at(g.them, TurnStep::DeclareAttackers);
    g.s.board().set_priority(g.me);
    assert!(!g.offers_cast(spell));
    let attacker = g.s.permanent_at(creature).unwrap();
    g.s.declare_attacker(attacker, g.me);
    assert!(g.offers_cast(spell));
    g.s.board().set_priority(g.them);
    assert!(!g.offers_cast(theirs));
    g.s.board().set_priority(g.me);
    g.s.choose_attacked(attacker, AttackTarget::Planeswalker(walker));
    assert!(g.offers_cast(spell));
    g.s.choose_attacked(attacker, AttackTarget::Battle(battle));
    assert!(g.offers_cast(spell));
    g.at(g.them, TurnStep::DeclareBlockers);
    g.s.board().set_priority(g.me);
    assert!(!g.offers_cast(spell));
}

#[test]
fn a_tally_read_only_by_a_cast_condition_has_a_place_in_the_game() {
    static LIFE: CardDef = card(
        "Test Life",
        &[CREATURE.cast_only_if(&Condition::Compare(
            Amount::Tally(
                Players::You,
                vellum_card::Tally::LifeGained,
                vellum_card::Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &FIRST, &LIFE]);
    let mut g = Game::with(
        &TABLE,
        &[(20, LAND.name), (2, FIRST.name), (1, LIFE.name)],
        Profile::EXACT,
    );
    let spell = g.give(g.me, LIFE.name, Zone::Hand);
    for _ in 0..2 {
        assert!(!g.offers_cast(spell));
        let gain = g.give(g.me, FIRST.name, Zone::Hand);
        g.pick(cast(gain));
        g.pass_both();
    }
    assert!(g.offers_cast(spell));
}

/// "You may cast this spell as though it had flash if X is 1 or less" bounds X only for a cast
/// that needs the permission (see CR 601.3b).
#[test]
fn x_is_bounded_only_when_the_flash_permission_is_needed() {
    static LITTLE_X: Condition =
        Condition::Compare(Amount::X, Comparison::AtMost, Amount::Fixed(1));
    static SCRY: CardDef = card(
        "Test Little X",
        &[Face::EMPTY
            .cost(mana("{X}"))
            .types(Types::SORCERY)
            .flash_if(&LITTLE_X)
            .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &SCRY]);
    for (step, xs) in [(TurnStep::PrecombatMain, 3), (TurnStep::Upkeep, 2)] {
        let mut g = Game::with(&TABLE, &[(20, LAND.name), (1, SCRY.name)], Profile::EXACT);
        for _ in 0..2 {
            g.give(g.me, LAND.name, Zone::Battlefield);
        }
        let spell = g.give(g.me, SCRY.name, Zone::Hand);
        g.at(g.me, step);
        g.pick(cast(spell));
        let announcing = g.current();
        assert_eq!(announcing.kind, DecisionKind::X);
        assert_eq!(announcing.len(), xs, "{step:?}: {announcing:?}");
    }
}

/// "You may cast this spell as though it had flash if it targets a permanent you control" lets the
/// spell be cast at instant speed only for such a permanent, and is no limit in its caster's main
/// phase (see CR 601.3b).
#[test]
fn a_target_that_gives_flash_is_needed_only_outside_sorcery_timing() {
    static YOURS: Condition = Condition::Is(
        this(),
        Filter::Targets {
            what: &Recipients::Permanents(permanents(yours())),
            only: false,
        },
    );
    static TAPPER: CardDef = card(
        "Test Tapper",
        &[Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::SORCERY)
            .flash_if(&YOURS)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::permanent(Filter::Any))
                .effect(&destroy(target()))])],
    );
    static BEAR: CardDef = card("Test Bear", &[CREATURE]);
    static OGRE: CardDef = card("Test Ogre", &[CREATURE.power_toughness(3, 3)]);
    static TABLE: CardTable = CardTable::new(&[&LAND, &TAPPER, &BEAR, &OGRE]);
    // The step, whether I control a creature and a land, and how many targets are offered.
    for (step, mine, targets) in [
        (TurnStep::PrecombatMain, false, 1),
        (TurnStep::PrecombatMain, true, 3),
        (TurnStep::Upkeep, false, 0),
        (TurnStep::Upkeep, true, 2),
    ] {
        let deck = &[
            (20, LAND.name),
            (1, TAPPER.name),
            (1, BEAR.name),
            (1, OGRE.name),
        ];
        let mut g = Game::with(&TABLE, deck, Profile::EXACT);
        g.give(g.them, OGRE.name, Zone::Battlefield);
        if mine {
            g.give(g.me, BEAR.name, Zone::Battlefield);
            g.give(g.me, LAND.name, Zone::Battlefield);
        }
        let spell = g.give(g.me, TAPPER.name, Zone::Hand);
        g.at(g.me, step);
        assert_eq!(g.offers_cast(spell), targets > 0, "{step:?} {mine}");
        // A single target is chosen for the player.
        if targets > 1 {
            g.pick(cast(spell));
            let choosing = g.current();
            assert_eq!(choosing.kind, DecisionKind::Target);
            assert_eq!(choosing.len(), targets, "{step:?} {mine}: {choosing:?}");
        }
    }
}
