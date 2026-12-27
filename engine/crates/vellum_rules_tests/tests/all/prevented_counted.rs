//! "If a source would deal damage to equipped creature, prevent X of that damage, where X is the
//! number of creatures you control" ([`vellum_card::Rewrite::PreventCounted`]): how much of each
//! damage is prevented as creatures come and go and as the permanents change controllers. And "you may
//! prevent X of that damage" ([`vellum_card::Rewrite::MayPreventCounted`]) of damage to a player: who
//! is asked, how often, and what a "no" leaves.

use vellum_card::effect::build::{
    add_mana, creature as a_creature, deal_damage_to, permanents, sequence, target_player, you,
    yours,
};
use vellum_card::mana;
use vellum_card::phrases::damage_times;
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Cost, DamageMatch, Face, Filter, Governed, Keywords, ManaColor,
    ManaCost, ManaSet, Objects, Players, Purpose, Recipients, Replacement, RuleChange, Subtype,
    Subtypes, TargetSpec, Types, When,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Payment, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static TO_HOST: DamageMatch = DamageMatch {
    to: Some(Recipients::Permanents(Objects::AttachedTo)),
    ..DamageMatch::ANY
};
static SHIELD: CardDef = card(
    "Test Counting Shield",
    &[FREE.types(Types::ARTIFACT).abilities(&[Ability::replacing(
        &Replacement::prevents_counted_damage(
            &TO_HOST,
            &Amount::Count(&permanents(Filter::All(&[a_creature(), yours()]))),
        ),
    )])],
);
static BEAST: CardDef = card(
    "Test Beast",
    &[FREE.types(Types::CREATURE).power_toughness(2, 30)],
);
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&damage_times(&DamageMatch::ANY, 2))])],
);
static UNPREVENTABLE: CardDef = card(
    "Test Unpreventable Damage",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SHIELD, &BEAST, &DOUBLER, &UNPREVENTABLE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, SHIELD.name),
    (6, BEAST.name),
    (1, DOUBLER.name),
    (1, UNPREVENTABLE.name),
];

/// A game in which `me` controls a creature with the shield attached, and `them` another creature.
fn equipped() -> (Game, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let host = g.give(g.me, BEAST.name, Zone::Battlefield);
    let shield = g.give(g.me, SHIELD.name, Zone::Battlefield);
    g.s.board().attach(shield, host);
    let theirs = g.give(g.them, BEAST.name, Zone::Battlefield);
    (g, [host, shield, theirs])
}

/// Deals `amount` noncombat damage from `source` to `to`, and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Slot, amount: u8) -> u8 {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let to = Recipient::Permanent(g.s.object_ref(to));
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

#[test]
fn each_damage_is_less_by_the_creatures_its_controller_has_then() {
    let (mut g, [host, _, theirs]) = equipped();
    assert_eq!(deal(&mut g, theirs, host, 5), 4);
    assert_eq!(deal(&mut g, theirs, host, 5), 4, "nothing is used up");
    let other = g.give(g.me, BEAST.name, Zone::Battlefield);
    g.give(g.them, BEAST.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, theirs, host, 5), 3);
    assert_eq!(deal(&mut g, theirs, host, 2), 0);
    assert_eq!(deal(&mut g, host, host, 5), 3, "from any source");
    assert_eq!(deal(&mut g, theirs, other, 5), 5, "to another creature");
}

/// A shield attached to another player's creature counts the creatures of its own controller, and
/// with none it prevents nothing.
#[test]
fn the_shields_controller_counts_and_not_the_creatures() {
    let (mut g, [host, shield, theirs]) = equipped();
    g.give(g.me, BEAST.name, Zone::Battlefield);
    g.give(g.me, BEAST.name, Zone::Battlefield);
    g.s.board().attach(shield, theirs);
    assert_eq!(deal(&mut g, host, theirs, 5), 2);

    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let shield = g.give(g.me, SHIELD.name, Zone::Battlefield);
    let theirs = g.give(g.them, BEAST.name, Zone::Battlefield);
    g.s.board().attach(shield, theirs);
    assert_eq!(deal(&mut g, theirs, theirs, 5), 5);
}

#[test]
fn two_shields_each_prevent_their_count() {
    let (mut g, [host, _, theirs]) = equipped();
    let second = g.give(g.me, SHIELD.name, Zone::Battlefield);
    g.s.board().attach(second, host);
    assert_eq!(deal(&mut g, theirs, host, 5), 3);
}

/// Offered first, the prevention applies before the multiplier: 3 is 2 and then 4.
#[test]
fn the_count_is_ordered_with_a_multiplier_and_skipped_where_nothing_can_be_prevented() {
    let (mut g, [host, _, theirs]) = equipped();
    g.give(g.them, DOUBLER.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, theirs, host, 3), 4);
    g.give(g.them, UNPREVENTABLE.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, theirs, host, 3), 6);
}

static TO_A_PLAYER: DamageMatch = DamageMatch {
    to: Some(Recipients::Players(Players::EachPlayer)),
    ..DamageMatch::ANY
};
const CLERIC: Face = FREE
    .types(Types::CREATURE)
    .subtypes(Subtypes::of(&[Subtype::Cleric]))
    .power_toughness(3, 4);
/// "If a source would deal damage to a player, you may prevent X of that damage, where X is the
/// number of Clerics you control."
static ALCHEMIST: CardDef = card(
    "Test Alchemist",
    &[CLERIC.abilities(&[Ability::replacing(
        &Replacement::may_prevent_counted_damage(
            &TO_A_PLAYER,
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Cleric),
                yours(),
            ]))),
        ),
    )])],
);
static ACOLYTE: CardDef = card("Test Acolyte", &[CLERIC.keywords(Keywords::LIFELINK)]);
/// "This deals 4 damage to each player."
static BLAST: CardDef = card(
    "Test Blast",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&deal_damage_to(Players::EachPlayer, 4))])],
);
/// "This deals 4 damage to target player."
static BOLT: CardDef = card(
    "Test Bolt",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&deal_damage_to(target_player(), 4))])],
);
/// "{T}: Add {U}. This deals 1 damage to you."
static WASTES: CardDef = card(
    "Test Wastes",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Blue)),
                deal_damage_to(you(), 1),
            ]),
        )])],
);
/// A sorcery that costs {U} and does nothing.
static DIVE: CardDef = card(
    "Test Dive",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY.cost(mana("{U}"))
    }
    .types(Types::SORCERY)
    .abilities(&[Ability::spell()])],
);
static MAY_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ALCHEMIST,
    &ACOLYTE,
    &BLAST,
    &BOLT,
    &WASTES,
    &DIVE,
    &BEAST,
    &DOUBLER,
    &UNPREVENTABLE,
]);
const MAY_DECK: &Decklist = &[
    (30, LAND.name),
    (2, ALCHEMIST.name),
    (4, ACOLYTE.name),
    (3, BLAST.name),
    (3, BOLT.name),
    (1, WASTES.name),
    (1, DIVE.name),
    (2, BEAST.name),
    (1, DOUBLER.name),
    (1, UNPREVENTABLE.name),
];

/// A game in which the starting player controls the alchemist and `acolytes` more Clerics.
fn alchemist(acolytes: usize) -> Game {
    let mut g = Game::with(&MAY_CARDS, MAY_DECK, Profile::EXACT);
    g.give(g.me, ALCHEMIST.name, Zone::Battlefield);
    for _ in 0..acolytes {
        g.give(g.me, ACOLYTE.name, Zone::Battlefield);
    }
    g
}

/// `player` casts `spell`, at `target` if it has one, and both players let it resolve.
fn cast_at(g: &mut Game, player: Seat, spell: &CardDef, target: Option<Seat>) {
    let spell = g.give(player, spell.name, Zone::Hand);
    g.main(player);
    g.pick(cast(spell));
    if let Some(target) = target {
        g.pick(Opt::Player(target));
    }
    g.pass_both();
}

/// Answers the open question, which the starting player must be asked: `amount` of the damage to
/// `to`.
fn answer(g: &mut Game, to: Seat, amount: u16, yes: bool) {
    let d = g.current();
    assert_eq!(
        (d.kind, d.prompt.purpose, d.player),
        (DecisionKind::YesNo, Purpose::MayPrevent, g.me)
    );
    assert_eq!(d.prompt.prevents_damage_to(), Some(to));
    assert_eq!(d.prompt.count, amount);
    g.pick(if yes { Opt::Yes } else { Opt::No });
}

/// The life totals of the starting player and of the other, with nothing left to answer.
fn life(g: &mut Game) -> (i64, i64) {
    assert_eq!(g.current().kind, DecisionKind::Priority);
    (
        g.s.player(g.me).life().into(),
        g.s.player(g.them).life().into(),
    )
}

/// "The choice for each player is made separately."
#[test]
fn damage_to_two_players_is_two_choices() {
    let mut g = alchemist(1);
    let (me, them) = (g.me, g.them);
    cast_at(&mut g, me, &BLAST, None);
    answer(&mut g, me, 2, true);
    answer(&mut g, them, 2, false);
    assert_eq!(life(&mut g), (18, 16));
    // The other player's damage may be prevented too, and nothing was used up.
    cast_at(&mut g, them, &BLAST, None);
    let first = g.current().prompt.prevents_damage_to().unwrap();
    answer(&mut g, first, 2, false);
    answer(&mut g, if first == me { them } else { me }, 2, true);
    assert_eq!(life(&mut g), if first == me { (14, 14) } else { (16, 12) });
}

/// The Clerics are counted as the damage would be dealt, and prevent no more than there is.
#[test]
fn as_many_clerics_as_damage_prevent_all_of_it() {
    let mut g = alchemist(4);
    let me = g.me;
    let them = g.them;
    cast_at(&mut g, them, &BOLT, Some(me));
    answer(&mut g, me, 4, true);
    assert_eq!(life(&mut g), (20, 20));
}

/// Each asks for itself, and the second only while there is damage left.
#[test]
fn two_of_them_are_two_choices() {
    for acolytes in [0, 1] {
        let mut g = alchemist(acolytes);
        g.give(g.me, ALCHEMIST.name, Zone::Battlefield);
        let x = u16::try_from(acolytes).unwrap() + 2;
        let (me, them) = (g.me, g.them);
        cast_at(&mut g, them, &BOLT, Some(me));
        answer(&mut g, me, x, true);
        answer(&mut g, me, x.min(4 - x), true);
        assert_eq!(life(&mut g), (20, 20));
    }
    let mut g = alchemist(2);
    g.give(g.me, ALCHEMIST.name, Zone::Battlefield);
    let (me, them) = (g.me, g.them);
    cast_at(&mut g, them, &BOLT, Some(me));
    answer(&mut g, me, 4, true);
    assert_eq!(life(&mut g), (20, 20), "the second is not asked about none");
    cast_at(&mut g, them, &BOLT, Some(me));
    answer(&mut g, me, 4, false);
    answer(&mut g, me, 4, false);
    assert_eq!(life(&mut g), (16, 20));
}

/// See CR 615.12. Nor is anyone asked about damage to a creature.
#[test]
fn nobody_is_asked_about_other_damage() {
    let mut g = alchemist(1);
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, BEAST.name, Zone::Battlefield);
    let mine = g.give(me, BEAST.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, theirs, mine, 5), 5);
    g.give(them, UNPREVENTABLE.name, Zone::Battlefield);
    cast_at(&mut g, them, &BOLT, Some(me));
    assert_eq!(life(&mut g), (16, 20));
}

/// The player dealt the damage orders the effects (see CR 616.1), and the alchemist's controller
/// answers for theirs.
#[test]
fn the_damaged_player_orders_it_with_a_multiplier() {
    for (first, dealt) in [(ALCHEMIST.name, 6), (DOUBLER.name, 7)] {
        let mut g = alchemist(0);
        let doubler = g.give(g.them, DOUBLER.name, Zone::Battlefield);
        let (me, them) = (g.me, g.them);
        cast_at(&mut g, me, &BOLT, Some(them));
        let d = g.current();
        assert_eq!((d.player, d.prompt.purpose), (them, Purpose::Replace));
        if first == DOUBLER.name {
            g.pick(Opt::Object(doubler));
        } else {
            let alchemist = (g.s.battlefield().iter().copied())
                .find(|&slot| g.s.definition_name(&g.t, slot) == ALCHEMIST.name);
            g.pick(Opt::Object(alchemist.unwrap()));
        }
        answer(&mut g, them, 1, true);
        assert_eq!(life(&mut g), (20, 20 - dealt));
    }
}

/// Lifelink gains what is dealt after the prevention. A run that can't stop to ask prevents damage
/// to the alchemist's controller, and none to another player.
#[test]
fn lifelink_counts_what_is_left() {
    let mut g = alchemist(1);
    let linked = g.give(g.them, ACOLYTE.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(linked);
    for (to, dealt) in [(g.me, 3), (g.them, 5)] {
        let to = Recipient::Player(to);
        let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
        let deal = crate::facade::combat::damage::deal(&mut game, source, to, 5, true);
        assert_eq!(deal.unwrap(), dealt);
    }
    assert_eq!(life(&mut g), (17, 23));
}

/// The damage of a mana ability is a choice too, whoever activates it.
#[test]
fn the_damage_of_a_mana_ability_is_asked_about() {
    for (yes, left) in [(true, 20), (false, 19)] {
        let mut g = alchemist(0);
        let them = g.them;
        // As a player who taps lands by hand is offered it.
        g.s.set_profile(Profile {
            payment: Payment::Manual,
            ..Profile::EXACT
        });
        let slot = g.give(them, WASTES.name, Zone::Battlefield);
        // With a land to play, the player keeps priority.
        g.give(them, LAND.name, Zone::Hand);
        g.main(them);
        g.pick(Opt::Mana {
            slot,
            color: ManaColor::Blue,
        });
        answer(&mut g, them, 1, yes);
        assert_eq!(life(&mut g), (20, left));
        assert!(g.s.object(slot).is_tapped());
    }
}

/// So is that of one a payment activates by itself.
#[test]
fn the_damage_of_a_land_tapped_for_a_spell_is_asked_about() {
    for (yes, left) in [(true, 20), (false, 19)] {
        let mut g = alchemist(0);
        let them = g.them;
        g.give(them, WASTES.name, Zone::Battlefield);
        let spell = g.give(them, DIVE.name, Zone::Hand);
        g.main(them);
        g.pick(cast(spell));
        answer(&mut g, them, 1, yes);
        assert_eq!(life(&mut g), (20, left));
        assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    }
}

/// With no such permanent on the battlefield nobody is asked.
#[test]
fn damage_is_dealt_unasked_without_the_ability() {
    let mut g = Game::with(&MAY_CARDS, MAY_DECK, Profile::EXACT);
    let me = g.me;
    cast_at(&mut g, me, &BLAST, None);
    assert_eq!(life(&mut g), (16, 16));
}
