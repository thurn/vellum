//! "The next time a source of your choice would deal damage to any target this turn, prevent that
//! damage. If damage from a red source is prevented this way, this deals that much damage to the
//! source's controller" ([`vellum_card::Prevention::NextTimeDealtBackIf`], [CR 609.7a]): "The source is
//! chosen when the effect is created." Its color is read as it would deal the damage.
//!
//! [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a

use vellum_card::effect::build::{permanents, prevent_next_to_target_and_damage_controller_if};
use vellum_card::prelude::{
    Colors, Filter, Governed, ManaCost, RuleChange, TargetSpec, When, card,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, LayerSpec, Modification, Players, Types};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

/// "Prevent that damage. If damage from a red source is prevented this way, ..."
static PASSAGE: CardDef = card(
    "Test Passage",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().target(&TargetSpec::any_target()).effect(
            &prevent_next_to_target_and_damage_controller_if(&Filter::Colors(Colors::RED)),
        )],
        ..Face::EMPTY.cost(ManaCost::NONE)
    }],
);
/// A 3/3 with no color.
static OGRE: CardDef = card(
    "Test Ogre",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}
/// "All creatures are red."
static PAINT: CardDef = card(
    "Test Paint",
    &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: permanents(CREATURE),
        condition: None,
        modifications: &[Modification::SetColors(Colors::RED)],
    })])],
);
/// "Damage can't be prevented."
static UNPREVENTABLE: CardDef = card(
    "Test Unpreventable Damage",
    &[enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::PreventDamage { combat_only: false },
        when: When::Never,
    })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &PASSAGE, &OGRE, &PAINT, &UNPREVENTABLE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (3, PASSAGE.name),
    (4, OGRE.name),
    (1, PAINT.name),
    (1, UNPREVENTABLE.name),
];

fn life(g: &Game) -> [i64; 2] {
    [g.me, g.them].map(|player| i64::from(g.s.player(player).life()))
}

/// Casts the spell for `player`, who has priority, at `target`, and chooses `source` as it resolves.
fn protect(g: &mut Game, player: Seat, target: Opt, source: Slot) {
    let spell = g.give(player, PASSAGE.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(target);
    g.pass_both();
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::ChooseObject, player));
    g.pick_object(source);
}

/// Deals 2 damage outside combat, as an effect does, and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Recipient) -> u8 {
    let source = g.s.object_ref(source);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, 2, false).unwrap()
}

/// The color is that of the source as it deals the damage: an Ogre that was no color when it was
/// chosen is red by then, and the other way around.
#[test]
fn the_color_is_read_as_the_damage_would_be_dealt() {
    for (red_when_chosen, red_when_dealt) in
        [(false, true), (true, false), (true, true), (false, false)]
    {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let ogre = g.give(them, OGRE.name, Zone::Battlefield);
        g.give(them, OGRE.name, Zone::Battlefield);
        let red = [Zone::Graveyard, Zone::Battlefield];
        let paint = g.give(them, PAINT.name, red[usize::from(red_when_chosen)]);
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        protect(&mut g, me, Opt::Player(me), ogre);
        g.s.board()
            .place(paint, red[usize::from(red_when_dealt)])
            .unwrap();
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        assert_eq!(deal(&mut g, ogre, Recipient::Player(me)), 0);
        let back = if red_when_dealt { 2 } else { 0 };
        assert_eq!(
            life(&g),
            [20, 20 - back],
            "{red_when_chosen} {red_when_dealt}"
        );
        // The shield was used up either way.
        assert_eq!(deal(&mut g, ogre, Recipient::Player(me)), 2);
    }
}

/// The target may be an opponent or their creature, and the damage goes back to whoever controls the
/// source, the caster too.
#[test]
fn any_target_is_protected_and_the_caster_may_be_dealt_the_damage() {
    for creature in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let mine = g.give(me, OGRE.name, Zone::Battlefield);
        let theirs = g.give(them, OGRE.name, Zone::Battlefield);
        g.give(me, PAINT.name, Zone::Battlefield);
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        let (target, to) = if creature {
            (
                Opt::Object(theirs),
                Recipient::Permanent(g.s.object_ref(theirs)),
            )
        } else {
            (Opt::Player(them), Recipient::Player(them))
        };
        protect(&mut g, me, target, mine);
        assert_eq!(deal(&mut g, mine, to), 0);
        assert_eq!(life(&g), [18, 20]);
        assert_eq!(g.s.object(theirs).damage(), 0);
    }
}

/// Damage that can't be prevented is dealt, and none is dealt back. The shield stays
/// ([CR 615.12]): "Existing damage prevention shields won't be reduced by damage that can't be
/// prevented."
///
/// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
#[test]
fn damage_that_cant_be_prevented_is_dealt_and_none_is_dealt_back() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let ogre = g.give(them, OGRE.name, Zone::Battlefield);
    g.give(them, OGRE.name, Zone::Battlefield);
    g.give(them, PAINT.name, Zone::Battlefield);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    protect(&mut g, me, Opt::Player(me), ogre);
    let ban = g.give(them, UNPREVENTABLE.name, Zone::Battlefield);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert_eq!(deal(&mut g, ogre, Recipient::Player(me)), 2);
    assert_eq!(life(&g), [18, 20]);
    g.s.board().place(ban, Zone::Graveyard).unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert_eq!(deal(&mut g, ogre, Recipient::Player(me)), 0);
    assert_eq!(life(&g), [18, 18]);
}

/// Two of them against one source: the first damage uses up one, and the next the other.
#[test]
fn two_of_them_each_prevent_one_event() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let ogre = g.give(them, OGRE.name, Zone::Battlefield);
    g.give(them, OGRE.name, Zone::Battlefield);
    g.give(them, PAINT.name, Zone::Battlefield);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    protect(&mut g, me, Opt::Player(me), ogre);
    protect(&mut g, me, Opt::Player(me), ogre);
    for (dealt, left) in [(0, [20, 18]), (0, [20, 16]), (2, [18, 16])] {
        assert_eq!(deal(&mut g, ogre, Recipient::Player(me)), dealt);
        assert_eq!(life(&g), left);
    }
}

/// Two shields of one player do the same, so the player dealt the damage is not asked which applies.
/// Those of two players are not alike, since each player's spell would deal the damage back.
#[test]
fn shields_of_two_players_on_one_target_are_a_choice() {
    for mixed in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let ogre = g.give(them, OGRE.name, Zone::Battlefield);
        g.give(them, OGRE.name, Zone::Battlefield);
        g.give(them, PAINT.name, Zone::Battlefield);
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        protect(&mut g, me, Opt::Player(me), ogre);
        if mixed {
            g.main(them);
            protect(&mut g, them, Opt::Player(me), ogre);
        } else {
            protect(&mut g, me, Opt::Player(me), ogre);
        }
        g.at(them, TurnStep::BeginningOfCombat);
        let mut asked = 0;
        while g.s.turn().step() <= TurnStep::CombatDamage {
            let d = g.decide();
            match d.kind {
                DecisionKind::Attacker if !g.s.object(ogre).is_attacking() => {
                    g.pick(Opt::attack(ogre));
                }
                DecisionKind::Attacker | DecisionKind::Blocker => g.pick(Opt::Done),
                DecisionKind::ChooseObject => {
                    assert_eq!((d.player, d.len()), (me, 2));
                    asked += 1;
                    g.choose(Choice(0));
                }
                _ => g.choose(Choice(0)),
            }
        }
        assert_eq!(asked, i32::from(mixed));
        assert_eq!(life(&g), [20, 17], "{mixed}");
    }
}
