//! Costs an effect offers to take as it resolves (`Effect::MayPay`), through test devices
//! shaped like Eldrazi Obligator's "you may pay {1}{C}. If you do, gain control of target
//! creature" and Arrogant Poet's "you may pay 2 life. If you do, ..." (see CR 118.12,
//! CR 118.3, CR 119.4, CR 608.2g and CR 608.2b).
//!
//! Implements: none. Exercises the payment of mana, of life and of both, its decline, a
//! player who cannot pay, "when you do", "that player may pay" and a target that is gone.
//! [`owned_deaths`] has "return it to your hand unless target opponent pays 3 life".

mod chosen_prices;
mod owned_deaths;

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    cards_in, creature, may_choose_hidden, onto_battlefield, put_onto_battlefield, those, you,
};
use vellum_card::effect::build::{
    destroy, for_each_player, gain_life, if_then, if_you_do, may_pay, may_pay_cost, reflexive,
    sequence, target, that_player,
};
use vellum_card::{
    Ability, CardDef, Condition, Cost, CostPart, Face, Governed, ManaCost, ObjectAbility,
    PlayerRules, Players, Purpose, RuleChange, TargetSpec, Trigger, Types, When,
};
use vellum_card::{ChoiceEffect, Effect, Hybrid, Monocolored, Place, Prompt};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Outcome, Profile, Replay, Step, next};

/// "{0}: You may pay {1}. If you do, destroy target creature." and "{0}: Destroy target
/// creature."
static DEVICE: CardDef = CardDef {
    name: "Test Payment Device",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    may_pay(Players::You, ManaCost::generic(1)),
                    if_then(if_you_do(), &destroy(target())),
                ])),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&destroy(target())),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &DEVICE, &BEAR]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Payment Device"),
    (4, "Test Bear"),
];

struct Board {
    game: Game,
    device: Slot,
    bear: Slot,
    land: Option<Slot>,
}

/// The device on the starting player's battlefield, with a land of theirs if `land`, and
/// a bear on the other player's.
fn board(land: bool) -> Board {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let device = game.give(game.me, DEVICE.name, Zone::Battlefield);
    let land = land.then(|| game.give(game.me, LAND.name, Zone::Battlefield));
    let bear = game.give(game.them, BEAR.name, Zone::Battlefield);
    Board {
        game,
        device,
        bear,
        land,
    }
}

/// How many cards are in the other player's graveyard.
fn graveyard(b: &Board) -> u32 {
    b.game
        .s
        .zone(ZoneKey::Of(b.game.them, Zone::Graveyard))
        .count()
}

/// Activates the device's ability `index` at the bear, the only creature to target.
fn activate(b: &mut Board, index: u8) {
    b.game.pick(Opt::Activate {
        slot: b.device,
        ability: ObjectAbility::own(index),
    });
    assert!(!b.game.s.stack().is_empty());
}

/// The paying player is asked about the cost itself, and pays by tapping their land in the
/// middle of the resolution (CR 608.2g).
#[test]
fn a_payment_taps_a_land_as_it_resolves_and_the_effect_happens() {
    let mut b = board(true);
    activate(&mut b, 0);
    b.game.pass_both();
    let d = b.game.current();
    assert_eq!(d.kind, DecisionKind::YesNo);
    assert_eq!(d.player, b.game.me);
    assert_eq!(d.prompt.purpose, Purpose::MayPay);
    assert_eq!(d.prompt.cost, ManaCost::generic(1));
    b.game.pick(Opt::Yes);
    assert!(b.game.s.object(b.land.unwrap()).is_tapped());
    assert_eq!(graveyard(&b), 1);
}

#[test]
fn a_declined_payment_leaves_the_land_untapped_and_the_effect_undone() {
    let mut b = board(true);
    let bear = b.bear;
    activate(&mut b, 0);
    b.game.pass_both();
    b.game.pick(Opt::No);
    assert!(!b.game.s.object(b.land.unwrap()).is_tapped());
    assert_eq!(b.game.s.object(bear).zone(), Zone::Battlefield);
    assert!(b.game.s.stack().is_empty());
}

/// A player without the mana is not asked (CR 118.3), and the effect does not happen.
#[test]
fn a_player_who_cannot_pay_is_not_asked() {
    let mut b = board(false);
    let bear = b.bear;
    activate(&mut b, 0);
    b.game.pass_both();
    assert_eq!(b.game.current().kind, DecisionKind::Priority);
    assert!(b.game.s.stack().is_empty());
    assert_eq!(b.game.s.object(bear).zone(), Zone::Battlefield);
}

/// An ability whose only target is gone does not resolve (CR 608.2b), so nobody is asked to
/// pay.
#[test]
fn an_ability_whose_target_is_gone_asks_nothing() {
    let mut b = board(true);
    activate(&mut b, 0);
    activate(&mut b, 1);
    b.game.pass_both();
    assert_eq!(graveyard(&b), 1);
    b.game.pass_both();
    assert_eq!(b.game.current().kind, DecisionKind::Priority);
    assert!(b.game.s.stack().is_empty());
    assert!(!b.game.s.object(b.land.unwrap()).is_tapped());
}

const TWO_LIFE: Cost = Cost::of(ManaCost::NONE, &[CostPart::Life(2)]);

/// Each ability costs {0}. "You may pay 2 life. If you do, destroy target creature."; "You may
/// pay {4}. If you do, destroy target creature."; "You may pay {1} and 2 life. If you do,
/// destroy target creature."; "You may pay 2 life. When you do, destroy target creature.";
/// and "Each opponent may pay 2 life. If they do, you gain 3 life."
static LIFE_DEVICE: CardDef = CardDef {
    name: "Test Life Payment Device",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    may_pay_cost(Players::You, TWO_LIFE),
                    if_then(if_you_do(), &destroy(target())),
                ])),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    may_pay(Players::You, ManaCost::generic(4)),
                    if_then(if_you_do(), &destroy(target())),
                ])),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    may_pay_cost(
                        Players::You,
                        Cost::of(ManaCost::generic(1), &[CostPart::Life(2)]),
                    ),
                    if_then(if_you_do(), &destroy(target())),
                ])),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                may_pay_cost(Players::You, TWO_LIFE),
                reflexive(Condition::Did, 4),
            ])),
            Ability::triggered(&Trigger::REFLEXIVE)
                .target(&TargetSpec::creature())
                .effect(&destroy(target())),
            Ability::activated(Cost::NONE).effect(&for_each_player(
                Players::EachOpponent,
                &sequence(&[
                    may_pay_cost(that_player(), TWO_LIFE),
                    if_then(if_you_do(), &gain_life(Players::You, 3)),
                ]),
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Your life total can't change." (Platinum Emperion)
static STEADY: CardDef = CardDef {
    name: "Test Steady Life",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LIFE_CANT_CHANGE),
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static LIFE_CARDS: CardTable = CardTable::new(&[&LAND, &LIFE_DEVICE, &BEAR, &STEADY]);
const LIFE_DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Life Payment Device"),
    (4, "Test Bear"),
    (1, "Test Steady Life"),
];

/// The life device on the starting player's battlefield with `lands` lands of theirs, the
/// starting player at `life`, and a bear on the other player's battlefield.
fn life_board(life: i16, lands: usize) -> Board {
    let mut game = Game::with(&LIFE_CARDS, LIFE_DECK, Profile::EXACT);
    let device = game.give(game.me, LIFE_DEVICE.name, Zone::Battlefield);
    let mut land = None;
    for _ in 0..lands {
        land = Some(game.give(game.me, LAND.name, Zone::Battlefield));
    }
    let bear = game.give(game.them, BEAR.name, Zone::Battlefield);
    game.s.board().set_life(game.me, life);
    Board {
        game,
        device,
        bear,
        land,
    }
}

/// Activates the device's ability `index`, which targets the bear if it targets at all, and
/// lets it resolve.
fn resolve(b: &mut Board, index: u8) {
    activate(b, index);
    b.game.pass_both();
}

fn my_life(b: &Board) -> i16 {
    b.game.s.player(b.game.me).life()
}

/// Life alone is asked as "Pay 2 life?", and paying it is losing it (CR 119.4).
#[test]
fn a_life_payment_is_asked_and_paid_and_the_effect_happens() {
    let mut b = life_board(20, 0);
    resolve(&mut b, 0);
    let d = b.game.current();
    assert_eq!(d.kind, DecisionKind::YesNo);
    assert_eq!(d.player, b.game.me);
    assert_eq!(d.prompt.purpose, Purpose::UnlessPaysLife);
    b.game.pick(Opt::Yes);
    assert_eq!(my_life(&b), 18);
    assert_eq!(graveyard(&b), 1);
}

#[test]
fn a_declined_life_payment_changes_nothing() {
    let mut b = life_board(20, 0);
    resolve(&mut b, 0);
    b.game.pick(Opt::No);
    assert_eq!(my_life(&b), 20);
    assert_eq!(graveyard(&b), 0);
    assert!(b.game.s.stack().is_empty());
}

/// A player whose life total equals the payment can pay it (CR 119.4): "the player may do so
/// only if their life total is greater than or equal to the amount of the payment." They are
/// then at 0 life and lose the game as state-based actions are checked.
#[test]
fn a_player_at_exactly_the_payment_is_asked_pays_and_loses() {
    let mut b = life_board(2, 0);
    resolve(&mut b, 0);
    assert_eq!(b.game.current().prompt.purpose, Purpose::UnlessPaysLife);
    b.game.pick(Opt::Yes);
    assert_eq!(my_life(&b), 0);
    let them = b.game.them;
    let g = &mut b.game;
    let step = next(&mut g.s, &g.t, &mut g.x, &mut Replay);
    assert!(matches!(step, Step::Over(Outcome::Win(winner)) if winner == them));
}

/// One life short of the payment, the player is not asked (CR 118.3), and "if you do" does
/// nothing.
#[test]
fn a_player_short_of_the_payment_is_not_asked() {
    let mut b = life_board(1, 0);
    resolve(&mut b, 0);
    assert_eq!(b.game.current().kind, DecisionKind::Priority);
    assert_eq!(my_life(&b), 1);
    assert_eq!(graveyard(&b), 0);
    assert!(b.game.s.stack().is_empty());
}

/// A player whose life total can't change can't pay life, so they are not asked (see CR 119.8):
/// "In addition, a cost that involves having that player pay life can't be paid."
#[test]
fn a_player_whose_life_cant_change_is_not_asked() {
    let mut b = life_board(20, 0);
    b.game.give(b.game.me, STEADY.name, Zone::Battlefield);
    resolve(&mut b, 0);
    assert_eq!(b.game.current().kind, DecisionKind::Priority);
    assert_eq!(my_life(&b), 20);
    assert_eq!(graveyard(&b), 0);
}

/// {4} with three lands is not asked: Mana Vault's upkeep trigger resolves with no question in
/// Arena when its controller can't pay.
#[test]
fn four_mana_with_three_lands_is_not_asked() {
    let mut b = life_board(20, 3);
    resolve(&mut b, 1);
    assert_eq!(b.game.current().kind, DecisionKind::Priority);
    assert_eq!(graveyard(&b), 0);
}

/// {4} with four lands is asked, and paid by activating mana abilities in the middle of the
/// resolution (CR 608.2g).
#[test]
fn four_mana_with_four_lands_is_asked_and_paid_with_the_lands() {
    let mut b = life_board(20, 4);
    resolve(&mut b, 1);
    let d = b.game.current();
    assert_eq!(d.prompt.purpose, Purpose::MayPay);
    assert_eq!(d.prompt.cost, ManaCost::generic(4));
    b.game.pick(Opt::Yes);
    assert!(b.game.s.object(b.land.unwrap()).is_tapped());
    assert_eq!(graveyard(&b), 1);
}

/// Mana and life together are one question, paid in full or not at all.
#[test]
fn mana_and_life_are_asked_together_and_paid_together() {
    let mut b = life_board(20, 1);
    resolve(&mut b, 2);
    let d = b.game.current();
    assert_eq!(d.kind, DecisionKind::YesNo);
    assert_eq!(d.prompt.cost, ManaCost::generic(1));
    b.game.pick(Opt::Yes);
    assert_eq!(my_life(&b), 18);
    assert!(b.game.s.object(b.land.unwrap()).is_tapped());
    assert_eq!(graveyard(&b), 1);
}

/// Without the mana, life alone does not pay for mana and life together.
#[test]
fn mana_and_life_without_the_mana_is_not_asked() {
    let mut b = life_board(20, 0);
    resolve(&mut b, 2);
    assert_eq!(b.game.current().kind, DecisionKind::Priority);
    assert_eq!(my_life(&b), 20);
    assert_eq!(graveyard(&b), 0);
}

/// "When you do": the reflexive ability triggers on the payment (CR 603.12), so its target is
/// chosen after paying, and a decline puts nothing on the stack.
#[test]
fn when_you_do_triggers_only_on_a_payment() {
    let mut b = life_board(20, 0);
    resolve(&mut b, 3);
    b.game.pick(Opt::Yes);
    assert_eq!(my_life(&b), 18);
    assert_eq!(graveyard(&b), 0);
    assert_eq!(b.game.s.stack().len(), 1);
    b.game.pass_both();
    assert_eq!(graveyard(&b), 1);

    let mut b = life_board(20, 0);
    resolve(&mut b, 3);
    b.game.pick(Opt::No);
    assert!(b.game.s.stack().is_empty());
    assert_eq!(graveyard(&b), 0);
}

/// "Each opponent may pay 2 life. If they do, you gain 3 life": the opponent is asked, and
/// their payment is what "if they do" reads.
#[test]
fn that_player_is_asked_and_their_payment_counts() {
    let mut b = life_board(20, 0);
    resolve(&mut b, 5);
    let d = b.game.current();
    assert_eq!(d.kind, DecisionKind::YesNo);
    assert_eq!(d.player, b.game.them);
    b.game.pick(Opt::Yes);
    assert_eq!(b.game.s.player(b.game.them).life(), 18);
    assert_eq!(my_life(&b), 23);

    let mut b = life_board(20, 0);
    resolve(&mut b, 5);
    b.game.pick(Opt::No);
    assert_eq!(b.game.s.player(b.game.them).life(), 20);
    assert_eq!(my_life(&b), 20);
}

/// "You may put a creature card from your hand onto the battlefield. If you do, sacrifice it
/// unless you pay its mana cost reduced by {2}."
static FLASH: CardDef = vellum_card::card(
    "Test Flash",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), creature()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
            Effect::Choice(ChoiceEffect::PayItsReducedManaCostOrSacrifice {
                of: those(),
                less: 2,
            }),
        ]))])],
);
static THREE_DROP: CardDef = vellum_card::card(
    "Test Three Drop",
    &[Face::EMPTY
        .cost(ManaCost::generic(3))
        .types(Types::CREATURE)
        .power_toughness(3, 3)],
);
/// A creature card with no mana cost.
static NO_COST: CardDef = vellum_card::card(
    "Test No Cost",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

/// A creature card costing {2/W}{2/W}.
static TWOBRID: CardDef = vellum_card::card(
    "Test Twobrid",
    &[Face::EMPTY
        .cost(ManaCost {
            hybrid: Hybrid::NONE.with_monocolored(Monocolored::new([2, 0, 0, 0, 0])),
            ..ManaCost::NONE
        })
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static FLASH_CARDS: CardTable = CardTable::new(&[&LAND, &FLASH, &THREE_DROP, &NO_COST, &TWOBRID]);
const FLASH_DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Flash"),
    (4, "Test Three Drop"),
    (4, "Test No Cost"),
    (4, "Test Twobrid"),
];

/// P0 casts the test Flash with `creature` in hand and `lands` lands, and puts it onto the
/// battlefield. Returns the game and the creature.
fn flashed(creature: &CardDef, lands: usize) -> (Game, Slot) {
    let mut g = Game::with(&FLASH_CARDS, FLASH_DECK, Profile::EXACT);
    let flash = g.give(g.me, FLASH.name, Zone::Hand);
    let creature = g.give(g.me, creature.name, Zone::Hand);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g.main(g.me);
    g.pick(cast(flash));
    g.pass_both();
    g.pick(Opt::Object(creature));
    (g, creature)
}

/// {3} reduced by {2} is {1}: one land pays it, and the creature stays.
#[test]
fn the_reduced_cost_is_paid_and_the_creature_stays() {
    let (mut g, creature) = flashed(&THREE_DROP, 1);
    assert_eq!(g.current().kind, DecisionKind::YesNo);
    g.pick(Opt::Yes);
    assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
}

#[test]
fn a_creature_that_is_not_paid_for_is_sacrificed() {
    let (mut g, creature) = flashed(&THREE_DROP, 1);
    g.pick(Opt::No);
    assert_eq!(g.s.object(creature).zone(), Zone::Graveyard);
    let (g, creature) = flashed(&THREE_DROP, 0);
    assert_eq!(g.s.object(creature).zone(), Zone::Graveyard);
}

#[test]
fn a_creature_with_no_mana_cost_cannot_be_paid_for() {
    let (g, creature) = flashed(&NO_COST, 3);
    assert_eq!(g.s.object(creature).zone(), Zone::Graveyard);
}

/// The reduction takes one {2/W} symbol's generic half, so one Plains pays the other.
#[test]
fn the_reduction_takes_the_generic_half_of_a_hybrid_symbol() {
    let (mut g, creature) = flashed(&TWOBRID, 1);
    g.pick(Opt::Yes);
    assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
}
