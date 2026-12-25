//! "You may activate loyalty abilities of [this] twice this turn" is for that player alone. Anyone
//! else is held to [CR 606.3]: "A player may activate a loyalty ability of a permanent they control
//! any time they have priority and the stack is empty during a main phase of their turn, but only if
//! no player has previously activated a loyalty ability of that permanent that turn."
//!
//! [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063

use vellum_card::{Governed, Objects, PermanentRule, Players, RuleChange, When};

use vellum_card::effect::build::change_rule;

use super::LAND;
use super::cast::Game;
use super::events::{resolve_all, with_game};
use crate::facade::card::{Ability, CardDef, Face, ObjectAbility, Types};
use crate::facade::state::{Duration, Zone};
use crate::facade::{CardTable, Decklist, Opt, Profile, continuous};

static TWICE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::This,
        rule: PermanentRule::ActivateLoyaltyTwice,
    },
    when: When::AsUsual,
};
static AT_INSTANT_SPEED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ActivateLoyaltyAbilities(Objects::This),
    when: When::AsInstant,
};
static WALKER: CardDef = CardDef {
    name: "Test Twofold Walker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        has_mana_cost: true,
        abilities: &[
            Ability::loyalty(1).effect(&change_rule(&TWICE, vellum_card::Duration::EndOfTurn)),
            Ability::rule_change(&AT_INSTANT_SPEED),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};
static CARDS: CardTable = CardTable::new(&[&LAND, &WALKER]);
const DECK: &Decklist = &[(9, LAND.name), (1, WALKER.name)];

#[test]
fn only_the_player_told_so_may_activate_a_second_loyalty_ability() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let walker = g.give(me, WALKER.name, Zone::Battlefield);
    let their_land = g.give(them, LAND.name, Zone::Battlefield);
    let activate = Opt::Activate {
        slot: walker,
        ability: ObjectAbility::own(0),
    };
    g.pick(activate);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(offers(&mut g, activate), "I may activate a second one");

    let stolen = g.s.object_ref(walker);
    with_game(&g.t, &mut g.s, &mut g.x, their_land, |game, resolution| {
        let stolen = game.state().permanent(stolen).unwrap();
        continuous::gain_control(game, resolution, stolen, Duration::Indefinite).unwrap();
    });
    g.s.board().set_priority(them);
    assert!(!offers(&mut g, activate), "they may not");
    assert_eq!(g.s.controller(walker), them);
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    (0..d.len()).any(|i| d.candidates.option(crate::facade::Choice::at(i)) == Some(opt))
}
