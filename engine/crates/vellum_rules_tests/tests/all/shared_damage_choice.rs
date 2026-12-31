//! Which of the damage dealt at one time a shield or a redirection of a limited amount applies to,
//! where it can't apply to all of it (see CR 615.7), with test-only cards.

use vellum_card::effect::build::{creature, prevent_damage, redirect_next_to_any_target};
use vellum_card::prelude::*;
use vellum_card::{DamageSharePart, Purpose};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
/// The same creature by another name, so that it is told from the others.
static OX: CardDef = card(
    "Test Ox",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
static VIPER: CardDef = card(
    "Test Viper",
    &[FREE
        .types(Types::CREATURE)
        .keywords(Keywords::DEATHTOUCH)
        .power_toughness(1, 9)],
);
/// "Prevent the next 3 damage that would be dealt to you and/or permanents you control this turn. If
/// damage is prevented this way, this deals that much damage to any target."
static DEFLECTION: CardDef = card(
    "Test Deflection",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_amount_to_yours_then(&Amount::Fixed(3), 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage_to_target()),
    ])],
);
/// "Prevent the next 2 damage that would be dealt to target creature this turn."
static SALVE: CardDef = card(
    "Test Salve",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&prevent_damage(
            Recipients::Permanents(target()),
            Prevention::Next(2),
            None,
            PreventSide::To,
            false,
        ))])],
);
/// "The next 2 damage that a source of your choice would deal to you and/or permanents you control
/// this turn is dealt to any target instead."
static DETOUR: CardDef = card(
    "Test Detour",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&redirect_next_to_any_target(2))])],
);
const fn to_everything(amount: u8) -> Effect {
    Effect::DealDamage {
        to: Recipients::Both(
            Players::EachPlayer,
            Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: creature(),
            },
        ),
        amount: Amount::Fixed(amount),
    }
}
/// An artifact with "{0}: This deals 2 damage to each player and each creature." and the same of 1.
static QUAKER: CardDef = card(
    "Test Quaker",
    &[FREE.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE).effect(&to_everything(2)),
        Ability::activated(Cost::NONE).effect(&to_everything(1)),
    ])],
);
/// "Damage can't be prevented."
static NO_PREVENTION: CardDef = card(
    "Test No Prevention",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        })])],
);
static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &VIPER,
    &DEFLECTION,
    &SALVE,
    &DETOUR,
    &QUAKER,
    &NO_PREVENTION,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (6, BEAR.name),
    (2, VIPER.name),
    (1, DEFLECTION.name),
    (1, SALVE.name),
    (1, DETOUR.name),
    (1, QUAKER.name),
    (1, NO_PREVENTION.name),
];
/// The same cards without the redirection, whose game has no card that replaces damage but shields.
static SHIELDS: CardTable =
    CardTable::new(&[&LAND, &BEAR, &OX, &VIPER, &DEFLECTION, &SALVE, &QUAKER]);
const SHIELD_DECK: &Decklist = &[
    (30, LAND.name),
    (6, BEAR.name),
    (1, OX.name),
    (2, VIPER.name),
    (1, DEFLECTION.name),
    (1, SALVE.name),
    (1, QUAKER.name),
];

fn shields() -> Game {
    Game::with(&SHIELDS, SHIELD_DECK, Profile::EXACT)
}

fn casts(g: &mut Game, name: &str, at: Opt) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    // An only target is not asked for.
    if g.current().kind == DecisionKind::Target {
        match at {
            Opt::Object(slot) => g.pick_object(slot),
            at => g.pick(at),
        }
    }
    g.pass_both();
}

/// The player with priority has `quaker` deal its damage.
fn quakes(g: &mut Game, quaker: Slot, ability: u8) {
    g.pick(Opt::Activate {
        slot: quaker,
        ability: ObjectAbility::own(ability),
    });
    g.pass_both();
}

fn life(g: &Game, player: Seat) -> i64 {
    i64::from(g.s.player(player).life())
}

fn damage(g: &Game, creature: Slot) -> u64 {
    g.s.object(creature).damage().into()
}

/// The numbers offered.
fn offered(d: &Decision) -> Vec<u64> {
    (0..d.len())
        .filter_map(
            |at| match d.candidates.option(crate::facade::Choice(at as u16)) {
                Some(Opt::Number(n)) => Some(n.into()),
                _ => None,
            },
        )
        .collect()
}

/// The open question must be about the `part` of `slot`, with `amount` damage, offering `numbers`.
/// It is answered with `n`.
fn shares(
    g: &mut Game,
    (part, slot, amount): (DamageSharePart, Slot, u16),
    numbers: &[u64],
    n: u8,
) {
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::DamageShare, "{d:?}");
    assert_eq!(d.player, g.me);
    assert_eq!(d.prompt.damage_share_of().unwrap().0, part);
    assert_eq!((d.about.sole(), d.prompt.count), (Some(slot), amount));
    assert_eq!(offered(&d), numbers);
    g.pick(Opt::Number(n));
}

/// Three of the six damage is prevented: the player says how much of it for each creature, and what is
/// left is prevented to them.
#[test]
fn one_source_damages_you_and_your_creatures() {
    use DamageSharePart::To;
    for (first, second, dealt) in [
        ((2, &[0, 1][..]), Some(1), [0, 1, 2]),
        ((2, &[0, 1]), Some(0), [0, 2, 1]),
        ((0, &[1, 2]), Some(1), [2, 1, 0]),
        ((1, &[0, 1, 2]), Some(1), [1, 1, 1]),
    ] {
        let mut g = shields();
        let (me, them) = (g.me, g.them);
        let quaker = g.give(me, QUAKER.name, Zone::Battlefield);
        let mine = [(); 2].map(|()| g.give(me, BEAR.name, Zone::Battlefield));
        let theirs = g.give(them, BEAR.name, Zone::Battlefield);
        casts(&mut g, DEFLECTION.name, Opt::Player(them));
        quakes(&mut g, quaker, 0);
        shares(&mut g, (To, mine[0], 2), &[0, 1, 2], first.0);
        if let Some(second) = second {
            shares(&mut g, (To, mine[1], 2), first.1, second);
        }
        assert_eq!(
            [
                damage(&g, mine[0]),
                damage(&g, mine[1]),
                (20 - life(&g, me)) as u64
            ],
            dealt
        );
        assert_eq!((damage(&g, theirs), life(&g, them)), (2, 20 - 2 - 3));
    }
}

#[test]
fn nothing_is_asked_where_the_shield_prevents_everything_or_protects_one() {
    let mut g = shields();
    let (me, them) = (g.me, g.them);
    let quaker = g.give(me, QUAKER.name, Zone::Battlefield);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    casts(&mut g, DEFLECTION.name, Opt::Player(them));
    quakes(&mut g, quaker, 1);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!((life(&g, me), damage(&g, mine)), (20, 0));
    assert_eq!(life(&g, them), 20 - 1 - 2);
    // One is left of the shield, and one creature is all it protects now.
    let mut g = shields();
    let quaker = g.give(me, QUAKER.name, Zone::Battlefield);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    casts(&mut g, SALVE.name, Opt::Object(mine));
    quakes(&mut g, quaker, 1);
    quakes(&mut g, quaker, 0);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!((life(&g, me), damage(&g, mine)), (17, 1));
}

/// Has `attackers` attack and each creature of `blocks` block its attacker, up to the first question
/// about the damage or the second main phase.
fn combat(g: &mut Game, active: Seat, attackers: &[Slot], blocks: &[(Slot, Slot)]) {
    g.main(active);
    let (mut attackers, mut blocks) = (attackers.iter(), blocks.iter());
    let mut to_block = None;
    loop {
        let d = g.current();
        if g.s.turn().step() == TurnStep::PostcombatMain || d.prompt.purpose == Purpose::DamageShare
        {
            return;
        }
        match d.kind {
            DecisionKind::Attacker => match attackers.next() {
                Some(&slot) => g.pick(Opt::attack(slot)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::Blocker => match blocks.next() {
                Some(&(blocker, attacker)) => {
                    to_block = Some(attacker);
                    g.pick(Opt::Block(blocker));
                }
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => g.pick_object(to_block.expect("a block")),
            _ => g.choose(crate::facade::Choice(0)),
        }
    }
}

/// Three unblocked creatures deal 2 damage each to the player and a fourth deals 2 to their blocker. The
/// shield of 3 can save the blocker, or be spent on the player.
#[test]
fn several_attackers_damage_you_and_your_blocker() {
    use DamageSharePart::From;
    for (saved, lost) in [(2, 5), (0, 3)] {
        let mut g = shields();
        let (me, them) = (g.me, g.them);
        let blocker = g.give(me, BEAR.name, Zone::Battlefield);
        let attackers = [BEAR.name, BEAR.name, BEAR.name, OX.name]
            .map(|name| g.give(them, name, Zone::Battlefield));
        casts(&mut g, DEFLECTION.name, Opt::Player(them));
        combat(&mut g, them, &attackers, &[(blocker, attackers[3])]);
        shares(&mut g, (From, attackers[3], 2), &[0, 1, 2], saved);
        let mut left = 3 - u64::from(saved);
        for (at, &attacker) in attackers[..3].iter().enumerate() {
            let most = left.min(2);
            let least = left.saturating_sub(2 * (2 - at as u64)).min(most);
            if least == most {
                left -= most;
                continue;
            }
            let numbers: Vec<u64> = (least..=most).collect();
            shares(&mut g, (From, attacker, 2), &numbers, most as u8);
            left -= most;
        }
        assert_eq!(damage(&g, blocker), 2 - u64::from(saved));
        assert_eq!(life(&g, me), 20 - lost);
    }
}

/// A shield on one creature that two creatures block: its controller has it prevent the damage of the
/// one with deathtouch.
#[test]
fn a_shield_on_one_creature_is_shared_out_among_its_blockers() {
    for from_bear in [1, 2] {
        let mut g = shields();
        let (me, them) = (g.me, g.them);
        let attacker = g.give(me, BEAR.name, Zone::Battlefield);
        let bear = g.give(them, BEAR.name, Zone::Battlefield);
        let viper = g.give(them, VIPER.name, Zone::Battlefield);
        casts(&mut g, SALVE.name, Opt::Object(attacker));
        combat(
            &mut g,
            me,
            &[attacker],
            &[(bear, attacker), (viper, attacker)],
        );
        shares(&mut g, (DamageSharePart::From, bear, 2), &[1, 2], from_bear);
        g.current();
        let dealt = damage(&g, attacker);
        // State-based actions destroy it on the way to the next decision.
        g.decide();
        let zone = g.s.object(attacker).zone();
        if from_bear == 1 {
            assert_eq!((zone, dealt), (Zone::Battlefield, 1));
        } else {
            assert_eq!(zone, Zone::Graveyard);
        }
    }
}

/// Harm's Way's ruling: "If you like, you can choose to redirect 1 damage that would be dealt by the
/// chosen source to each of two different recipients." It prevents nothing, so damage that can't be
/// prevented is shared out too.
#[test]
fn a_redirection_is_split_among_two_creatures() {
    for unpreventable in [false, true] {
        for (first, dealt) in [(2, [0, 2]), (1, [1, 1]), (0, [2, 0])] {
            let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
            let (me, them) = (g.me, g.them);
            if unpreventable {
                g.give(them, NO_PREVENTION.name, Zone::Battlefield);
            }
            let quaker = g.give(me, QUAKER.name, Zone::Battlefield);
            let mine = [(); 2].map(|()| g.give(me, BEAR.name, Zone::Battlefield));
            casts(&mut g, DETOUR.name, Opt::Player(them));
            g.pick_object(quaker);
            quakes(&mut g, quaker, 0);
            shares(&mut g, (DamageSharePart::To, mine[0], 2), &[0, 1, 2], first);
            if first < 2 {
                shares(
                    &mut g,
                    (DamageSharePart::To, mine[1], 2),
                    [&[0, 1, 2][..], &[0, 1]][usize::from(first)],
                    2 - first,
                );
            }
            assert_eq!([damage(&g, mine[0]), damage(&g, mine[1])], dealt);
            assert_eq!((life(&g, me), life(&g, them)), (18, 16));
        }
    }
}
