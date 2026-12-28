//! "You may activate loyalty abilities of [this] twice this turn" is for that player alone. Anyone
//! else is held to [CR 606.3]: "A player may activate a loyalty ability of a permanent they control
//! any time they have priority and the stack is empty during a main phase of their turn, but only if
//! no player has previously activated a loyalty ability of that permanent that turn."
//! An effect that lets a player activate each planeswalker they control again is for that player alone
//! too, and one player's extra activations don't use up another's.
//! "You may activate loyalty abilities of Jace planeswalkers you control ... any time you could cast
//! an instant" is for those planeswalkers and that player alone.
//!
//! [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063

use vellum_card::{Governed, Objects, PermanentRule, Players, RuleChange, When};

use vellum_card::effect::build::{change_rule, permanents};
use vellum_card::{Filter, Subtype, Subtypes};

use super::LAND;
use super::cast::Game;
use super::events::{resolve_all, with_game};
use crate::facade::card::{Ability, CardDef, Face, ObjectAbility, Types};
use crate::facade::continuous::rule_change;
use crate::facade::ids::Slot;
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
static ONCE_MORE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ExtraLoyaltyActivations(1),
    when: When::AsUsual,
};
static SHARED_WALKER: CardDef = CardDef {
    name: "Test Generous Walker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        has_mana_cost: true,
        abilities: &[
            Ability::loyalty(1).effect(&change_rule(&ONCE_MORE, vellum_card::Duration::EndOfTurn)),
            Ability::loyalty(2),
            Ability::rule_change(&AT_INSTANT_SPEED),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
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

/// I activate a planeswalker three times: once, and once more for each of two effects of its first
/// ability. An opponent who gains control of it then has no activation of it, until such an effect
/// gives them one of their own, which my activations haven't used up.
#[test]
fn each_player_has_their_own_extra_loyalty_activations() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &SHARED_WALKER]);
    const DECK: &Decklist = &[(9, LAND.name), (2, SHARED_WALKER.name)];
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let walker = g.give(me, SHARED_WALKER.name, Zone::Battlefield);
    let theirs = g.give(them, SHARED_WALKER.name, Zone::Battlefield);
    let more = |slot| Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    let plain = Opt::Activate {
        slot: walker,
        ability: ObjectAbility::own(1),
    };
    for _ in 0..2 {
        g.pick(more(walker));
        resolve_all(&g.t, &mut g.s, &mut g.x);
    }
    g.pick(plain);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(!offers(&mut g, plain), "two effects allow three");

    let stolen = g.s.object_ref(walker);
    with_game(&g.t, &mut g.s, &mut g.x, theirs, |game, resolution| {
        let stolen = game.state().permanent(stolen).unwrap();
        continuous::gain_control(game, resolution, stolen, Duration::Indefinite).unwrap();
    });
    g.s.board().set_priority(them);
    assert!(!offers(&mut g, plain), "my effects are not for them");
    g.pick(more(theirs));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    g.s.board().set_priority(them);
    assert!(offers(&mut g, plain), "their effect allows them one");
    g.pick(plain);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    g.s.board().set_priority(them);
    assert!(!offers(&mut g, plain), "and only one");
}

/// "You may activate loyalty abilities of Jace planeswalkers you control on any player's turn any
/// time you could cast an instant."
static JACES_AT_INSTANT_SPEED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ActivateLoyaltyAbilities(permanents(Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Subtype(Subtype::Jace),
        Filter::Whose(&Players::You),
    ]))),
    when: When::AsInstant,
};
const fn walker(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    }
}
const PLAIN: Face = Face {
    types: Types::PLANESWALKER,
    loyalty: Some(3),
    has_mana_cost: true,
    abilities: &[Ability::loyalty(1)],
    ..Face::EMPTY
};
static JACE: CardDef = walker(
    "Test Jace",
    &[PLAIN.subtypes(Subtypes::of(&[Subtype::Jace]))],
);
/// No Jace itself, with the static ability.
static HERALD: CardDef = walker(
    "Test Herald",
    &[Face {
        abilities: &[
            Ability::loyalty(1),
            Ability::rule_change(&JACES_AT_INSTANT_SPEED),
        ],
        ..PLAIN
    }],
);
/// No Jace itself, with a loyalty ability that says the same until end of turn.
static SCHEMER: CardDef = walker(
    "Test Schemer",
    &[Face {
        abilities: &[Ability::loyalty(1).effect(&change_rule(
            &JACES_AT_INSTANT_SPEED,
            vellum_card::Duration::EndOfTurn,
        ))],
        ..PLAIN
    }],
);

/// Whether the loyalty abilities of the planeswalker in `slot` have the timing of an instant now.
fn at_instant_speed(g: &mut Game, slot: Slot) -> bool {
    g.current();
    rule_change::loyalty_as_instant(&g.s, &g.t, slot)
}

/// A static ability lets me activate my Jace at instant speed: not the planeswalker that says so,
/// which is no Jace, and not my opponent theirs.
#[test]
fn a_static_ability_gives_instant_timing_to_the_planeswalkers_it_names() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &JACE, &HERALD]);
    const DECK: &Decklist = &[(9, LAND.name), (1, JACE.name), (1, HERALD.name)];
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, JACE.name, Zone::Battlefield);
    let jace = g.give(me, JACE.name, Zone::Battlefield);
    assert!(!at_instant_speed(&mut g, jace), "nothing says so yet");
    let herald = g.give(me, HERALD.name, Zone::Battlefield);
    assert!(at_instant_speed(&mut g, jace));
    assert!(!at_instant_speed(&mut g, herald), "it is no Jace");

    assert!(!at_instant_speed(&mut g, theirs), "it is for me alone");
}

/// An effect covers a Jace that arrives after it began ([CR 611.2c]), and ends with the turn: "it
/// can affect objects that weren't affected when that continuous effect began."
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[test]
fn an_effect_gives_instant_timing_to_a_planeswalker_that_arrives_later() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &JACE, &SCHEMER]);
    const DECK: &Decklist = &[(9, LAND.name), (1, JACE.name), (2, SCHEMER.name)];
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let schemer = g.give(me, SCHEMER.name, Zone::Battlefield);
    let other = g.give(me, SCHEMER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: schemer,
        ability: ObjectAbility::own(0),
    });
    resolve_all(&g.t, &mut g.s, &mut g.x);
    let jace = g.give(me, JACE.name, Zone::Battlefield);
    let theirs = g.give(them, JACE.name, Zone::Battlefield);
    assert!(at_instant_speed(&mut g, jace));
    assert!(!at_instant_speed(&mut g, other), "it is no Jace");
    assert!(!at_instant_speed(&mut g, theirs), "it is for me alone");

    g.s.expire(Duration::EndOfTurn);
    assert!(!at_instant_speed(&mut g, jace), "the turn is over");
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    (0..d.len()).any(|i| d.candidates.option(crate::facade::Choice::at(i)) == Some(opt))
}
