//! Mana in any combination of some colors that its player keeps as steps and phases end
//! (`Effect::AddManaKeptInColors`), with a test-only card. See [CR 106.4]: "Each player's mana
//! pool empties at the end of each step and phase, and the player is said to lose this mana."
//!
//! [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064

use vellum_card::ObjectAbility;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Colors, Cost, Duration, Face, ManaColor, Types,
    add_kept_mana_in_colors, card, you,
};
use vellum_kernel::mana_memory::Keeps;

use super::LAND;
use super::cast::Game;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const fn adding(amount: u8, until: Duration) -> vellum_card::Effect {
    let colors = Colors::RED.union(Colors::GREEN);
    add_kept_mana_in_colors(you(), Amount::Fixed(amount), colors, until)
}

/// "{0}: Add two mana in any combination of {R} and/or {G}. Until end of turn, you don't lose this
/// mana as steps and phases end." The second ability keeps its mana until end of combat, and the
/// third adds no mana.
static KEEPER: CardDef = card(
    "Test Color Keeper",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::activated(Cost::NONE).effect(&adding(2, Duration::EndOfTurn)),
        Ability::activated(Cost::NONE).effect(&adding(2, Duration::EndOfCombat)),
        Ability::activated(Cost::NONE).effect(&adding(0, Duration::EndOfTurn)),
    ])],
);

static CARDS: CardTable = CardTable::new(&[&KEEPER, &LAND]);
const DECK: &Decklist = &[(4, KEEPER.name), (30, LAND.name)];

/// The end of a step of combat, and of a step after combat, before the cleanup step.
const WITHIN_COMBAT: Keeps = Keeps {
    combat: true,
    turn: true,
};
const AFTER_COMBAT: Keeps = Keeps {
    combat: false,
    turn: true,
};

/// A game in which the ability `index` has resolved and each of its mana was given one of `picks`,
/// with one red mana already in the pool.
fn after(index: u8, picks: &[ManaColor]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let keeper = g.give(me, KEEPER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: keeper,
        ability: ObjectAbility::own(index),
    });
    g.s.add_mana(me, None, ManaColor::Red, 1).unwrap();
    g.pass_both();
    for &color in picks {
        let offered: Vec<Opt> = g.current().candidates.options().collect();
        let two = [ManaColor::Red, ManaColor::Green].map(|c| Opt::Number(c.index() as u8));
        assert_eq!(offered, two);
        g.pick(Opt::Number(color.index() as u8));
    }
    g
}

fn red_and_green(g: &Game) -> (u8, u8) {
    let pool = g.s.player(g.me).mana();
    (pool[ManaColor::Red], pool[ManaColor::Green])
}

#[test]
fn only_the_mana_it_added_outlasts_a_step() {
    use ManaColor::{Green, Red};
    for (picks, kept) in [
        ([Red, Green], (1, 1)),
        ([Red, Red], (2, 0)),
        ([Green, Green], (0, 2)),
    ] {
        let mut g = after(0, &picks);
        assert_eq!(red_and_green(&g), (kept.0 + 1, kept.1), "{picks:?}");
        for _ in 0..2 {
            g.s.empty_mana_pools(AFTER_COMBAT);
            assert_eq!(red_and_green(&g), kept, "{picks:?}");
        }
        g.s.empty_mana_pools(Keeps::default());
        assert_eq!(red_and_green(&g), (0, 0), "{picks:?}");
    }
}

/// What is left after some of it was spent is still kept, and mana added after all of it was spent
/// is not.
#[test]
fn spending_one_keeps_the_other() {
    let mut g = after(0, &[ManaColor::Red, ManaColor::Green]);
    let me = g.me;
    g.s.empty_mana_pools(AFTER_COMBAT);
    g.s.spend_mana(me, ManaColor::Red, 1);
    g.s.add_mana(me, None, ManaColor::Red, 1).unwrap();
    g.s.empty_mana_pools(AFTER_COMBAT);
    assert_eq!(red_and_green(&g), (0, 1));
}

#[test]
fn mana_kept_until_end_of_combat_is_lost_after_it() {
    let mut g = after(1, &[ManaColor::Red, ManaColor::Green]);
    g.s.empty_mana_pools(WITHIN_COMBAT);
    assert_eq!(red_and_green(&g), (1, 1));
    g.s.empty_mana_pools(AFTER_COMBAT);
    assert_eq!(red_and_green(&g), (0, 0));
}

#[test]
fn no_mana_asks_for_no_color() {
    let mut g = after(2, &[]);
    assert_eq!(red_and_green(&g), (1, 0));
    g.s.empty_mana_pools(AFTER_COMBAT);
    assert_eq!(red_and_green(&g), (0, 0));
}
