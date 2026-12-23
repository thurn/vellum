//! Abilities that trigger when an opponent gains control of a permanent from their controller,
//! where the permanent that has the ability changes control too (CR 603.10d): "Abilities that
//! trigger when a player loses control of an object or when a player’s opponent gains control
//! of an object from that player look back in time." A test-only creature says "Whenever an
//! opponent gains control of a permanent from you, you gain 1 life," as Zidane, Tantalus
//! Thief's last ability makes a Treasure, and a test-only sorcery takes every creature.

use vellum_card::effect::build::{gain_life, modify, permanents, you};
use vellum_card::{Duration, Filter, Modification, Players};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Subject, Trigger, Types};
use crate::facade::profile::Profile;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist};

static WARDEN: CardDef = vellum_card::definition::card(
    "Test Warden",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 4)
        .abilities(&[Ability::triggered(&Trigger::control_changes(
            Subject::A(Filter::Any),
            Players::EachOpponent,
            Players::You,
        ))
        .effect(&gain_life(you(), 1))])],
);

/// "Gain control of all creatures your opponents control until end of turn."
static SEIZE: CardDef = vellum_card::definition::card(
    "Test Seize",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::Control],
            Duration::EndOfTurn,
        ))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &WARDEN, &SEIZE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (6, BEAR.name),
    (2, WARDEN.name),
    (2, SEIZE.name),
];

/// The player who loses two creatures has one trigger for each, the one with the ability among
/// them, and gains 2 life. When the creatures go back in the cleanup step, the player who took
/// them had the ability, so that player has the two triggers and gains 2 life too.
#[test]
fn the_player_who_loses_the_permanent_with_the_ability_has_its_trigger() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let warden = g.give(them, WARDEN.name, Zone::Battlefield);
    let bear = g.give(them, BEAR.name, Zone::Battlefield);
    let seize = g.give(me, SEIZE.name, Zone::Hand);
    let life = |g: &Game| [g.s.player(me).life(), g.s.player(them).life()];
    let [mine, theirs] = life(&g);

    g.pick(cast(seize));
    while g.s.turn().active() == me {
        g.decide();
        g.choose(Choice(0));
    }
    for creature in [warden, bear] {
        assert_eq!(g.s.controller(creature), them);
    }
    assert_eq!(life(&g), [mine + 2, theirs + 2]);
}
