//! "This permanent can't be sacrificed." (`Governed::BeSacrificed`): no effect sacrifices the
//! permanent or offers it, and no cost that sacrifices it can be paid ([CR 101.2]): "When a rule
//! or effect allows or directs something to happen, and another effect states that it can't
//! happen, the "can't" effect takes precedence." So of "You can't sacrifice artifact creatures.",
//! which is about the permanents its filter accepts and not about the one that says it.
//!
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012

use vellum_card::effect::build::{
    change_rule, gain_life, if_then, lose_life, may_pay_cost, modify, sacrifice_chosen, sequence,
    target_player, this, you,
};
use vellum_card::prelude::{CANT_BE_SACRIFICED, you_cant_sacrifice};
use vellum_card::{Duration, Modification, TargetSpec};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, AbilityIx, CardDef, Condition, Cost, CostPart, Effect, Face, ManaColor, ManaSet,
    ObjectAbility, Players, Types,
};
use crate::facade::filter::Filter;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Payment, Profile};

const CREATURE: Filter = Filter::Types(Types::CREATURE);

/// A 2/2 creature that can't be sacrificed, with "Sacrifice this creature: Add {R}." and
/// "Sacrifice this creature: You gain 1 life."
static IDOL: CardDef = vellum_card::definition::card(
    "Test Idol",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::rule_change(&CANT_BE_SACRIFICED),
            Ability::mana(
                Cost::of_parts(&[CostPart::SACRIFICE]),
                ManaSet::one(ManaColor::Red),
            ),
            Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static BEAR: CardDef = vellum_card::definition::card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Sacrifice a creature: You gain 1 life."
static EATER: CardDef = vellum_card::definition::card(
    "Test Eater",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::part(&CostPart::sacrifice(CREATURE)))
                .effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// {0} sorcery: "Each player sacrifices a creature of their choice."
static EDICT: CardDef = vellum_card::definition::card(
    "Test Edict",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sacrifice_chosen(Players::EachPlayer, CREATURE, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// {R} sorcery: "You gain 5 life."
static RED: CardDef = vellum_card::definition::card(
    "Test Red Spell",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{R}"),
        abilities: &[Ability::spell().effect(&gain_life(you(), 5))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
const SACRIFICE_A_CREATURE: Cost = Cost::of_parts(&[CostPart::sacrifice(CREATURE)]);
/// {0} sorcery: "You may sacrifice a creature. If you do, you gain 5 life."
static HERALD: CardDef = vellum_card::definition::card(
    "Test Herald",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            may_pay_cost(you(), SACRIFICE_A_CREATURE),
            if_then(Condition::Did, &gain_life(you(), 5)),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// {0} sorcery: "You may sacrifice a creature or discard an enchantment
/// card. If you do, you gain 5 life."
static CHOOSER: CardDef = vellum_card::definition::card(
    "Test Chooser",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of_parts(&[CostPart::OneOf(&[
                    SACRIFICE_A_CREATURE,
                    Cost::of_parts(&[CostPart::discard(Filter::Types(Types::ENCHANTMENT))]),
                ])]),
            ),
            if_then(Condition::Did, &gain_life(you(), 5)),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A creature that can't be sacrificed, with "{0}: Sacrifice this creature. You lose 1 life."
static MARTYR: CardDef = vellum_card::definition::card(
    "Test Martyr",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[
            Ability::rule_change(&CANT_BE_SACRIFICED),
            Ability::activated(Cost::mana(vellum_card::ManaCost::NONE))
                .effect(&sequence(&[Effect::Sacrifice(this()), lose_life(you(), 1)])),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A creature with "You can't sacrifice artifact creatures."
static KEEPER: CardDef = vellum_card::definition::card(
    "Test Keeper",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::rule_change(&you_cant_sacrifice(Filter::All(&[
            CREATURE,
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// An artifact creature with "Sacrifice this creature: Add {R}."
static GOLEM: CardDef = vellum_card::definition::card(
    "Test Golem",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Red),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A creature with "{0}: This creature can't be sacrificed this turn.", "{0}: Target opponent gains
/// control of this creature.", and "{0}: This creature loses all abilities until end of turn."
static SLICK: CardDef = vellum_card::definition::card(
    "Test Slick",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            FREE.effect(&change_rule(&CANT_BE_SACRIFICED, Duration::EndOfTurn)),
            FREE.target(&TargetSpec::opponent()).effect(&modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            )),
            FREE.effect(&modify(
                this(),
                &[Modification::LoseAllAbilities],
                Duration::EndOfTurn,
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
const FREE: Ability = Ability::activated(Cost::mana(vellum_card::ManaCost::NONE));

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[
        &LAND, &IDOL, &BEAR, &EATER, &EDICT, &RED, &MARTYR, &HERALD, &CHOOSER, &KEEPER, &GOLEM,
        &SLICK,
    ]);
    let deck = &[
        (25, LAND.name),
        (2, IDOL.name),
        (1, HERALD.name),
        (1, CHOOSER.name),
        (3, BEAR.name),
        (1, EATER.name),
        (1, EDICT.name),
        (1, RED.name),
        (1, MARTYR.name),
        (1, KEEPER.name),
        (2, GOLEM.name),
        (1, SLICK.name),
    ];
    Game::with(
        &CARDS,
        deck,
        Profile {
            payment: Payment::KeepMostPayable,
            ..Profile::EXACT
        },
    )
}

const fn own(ability: u8) -> ObjectAbility {
    ObjectAbility::Own(AbilityIx::new(ability))
}

#[test]
fn no_cost_takes_a_permanent_that_cant_be_sacrificed() {
    let mut g = game();
    let idol = g.give(g.me, IDOL.name, Zone::Battlefield);
    let eater = g.give(g.me, EATER.name, Zone::Battlefield);
    let red = g.give(g.me, RED.name, Zone::Hand);
    let eat = Opt::Activate {
        slot: eater,
        ability: own(0),
    };
    let itself = Opt::Activate {
        slot: idol,
        ability: own(2),
    };
    assert!(!g.offers_cast(red), "its own mana costs its sacrifice");
    let d = g.current();
    assert_eq!(index_of(&d, itself), None);
    assert_eq!(index_of(&d, eat), None);

    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.pick(eat);
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(idol).zone(), Zone::Battlefield);
}

#[test]
fn an_edict_takes_another_creature_or_none() {
    for with_bear in [false, true] {
        let mut g = game();
        let idol = g.give(g.me, IDOL.name, Zone::Battlefield);
        let bear = with_bear.then(|| g.give(g.me, BEAR.name, Zone::Battlefield));
        let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
        let edict = g.give(g.me, EDICT.name, Zone::Hand);
        g.pick(cast(edict));
        g.pass_both();
        assert_eq!(g.s.object(idol).zone(), Zone::Battlefield);
        assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
        if let Some(bear) = bear {
            assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
        }
    }
}

#[test]
fn an_effect_that_sacrifices_it_does_the_rest() {
    let mut g = game();
    let martyr = g.give(g.me, MARTYR.name, Zone::Battlefield);
    let life = g.s.player(g.me).life();
    g.pick(Opt::Activate {
        slot: martyr,
        ability: own(1),
    });
    g.pass_both();
    assert_eq!(g.s.object(martyr).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(g.me).life(), life - 1);
}

/// A cost that a resolving effect offers never offers it.
#[test]
fn an_offered_sacrifice_does_not_offer_it() {
    for name in [HERALD.name, CHOOSER.name] {
        let mut g = game();
        let idol = g.give(g.me, IDOL.name, Zone::Battlefield);
        let spell = g.give(g.me, name, Zone::Hand);
        let life = g.s.player(g.me).life();
        g.pick(cast(spell));
        g.pass_both();
        // A player with a hand is asked for a card to discard even if none fits, since the
        // question must not tell what they hold.
        let d = g.current();
        assert_eq!(index_of(&d, Opt::Object(idol)), None, "{name}");
        if d.kind != DecisionKind::Priority {
            g.pick(Opt::Done);
        }
        assert_eq!(g.s.object(idol).zone(), Zone::Battlefield, "{name}");
        assert_eq!(g.s.player(g.me).life(), life, "{name}");
    }
}

/// The ban stops no opponent, and the creature that says it is no artifact.
#[test]
fn a_ban_on_your_artifact_creatures_leaves_the_rest() {
    let mut g = game();
    let keeper = g.give(g.me, KEEPER.name, Zone::Battlefield);
    let golem = g.give(g.me, GOLEM.name, Zone::Battlefield);
    let theirs = g.give(g.them, GOLEM.name, Zone::Battlefield);
    let edict = g.give(g.me, EDICT.name, Zone::Hand);
    g.pick(cast(edict));
    g.pass_both();
    assert_eq!(g.s.object(golem).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(keeper).zone(), Zone::Graveyard);
}

/// Its own mana ability is stopped too, until the creature that says so has left.
#[test]
fn a_ban_on_others_ends_as_what_says_it_leaves() {
    let mut g = game();
    let keeper = g.give(g.me, KEEPER.name, Zone::Battlefield);
    let golem = g.give(g.me, GOLEM.name, Zone::Battlefield);
    let eater = g.give(g.me, EATER.name, Zone::Battlefield);
    let red = g.give(g.me, RED.name, Zone::Hand);
    assert!(!g.offers_cast(red), "the golem can't make its mana");
    // The only creature the cost can take.
    g.pick(Opt::Activate {
        slot: eater,
        ability: own(0),
    });
    assert_eq!(g.s.object(keeper).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(golem).zone(), Zone::Battlefield);
    g.pass_both();
    assert!(g.offers_cast(red));
}

/// A resolved "it can't be sacrificed this turn" stops the opponent who takes the creature as well as
/// the player whose ability said it, and it grants no ability that the creature could lose.
#[test]
fn a_resolved_ban_stops_whoever_controls_the_creature() {
    for banned in [false, true] {
        let mut g = game();
        let slick = g.give(g.me, SLICK.name, Zone::Battlefield);
        let mine = g.give(g.me, EATER.name, Zone::Battlefield);
        let theirs = g.give(g.them, EATER.name, Zone::Battlefield);
        let eat = |slot| Opt::Activate {
            slot,
            ability: own(0),
        };
        if banned {
            g.pick(eat(slick));
            g.pass_both();
        }
        assert_eq!(index_of(&g.current(), eat(mine)).is_none(), banned);
        g.pick(Opt::Activate {
            slot: slick,
            ability: own(1),
        });
        // In response, the creature loses its abilities.
        g.pick(Opt::Activate {
            slot: slick,
            ability: own(2),
        });
        g.pass_both();
        g.pass_both();
        assert_eq!(g.s.controller(slick), g.them);
        // I pass, with nothing else to do, which `Game::pick` would skip.
        g.choose(Choice(0));
        let d = g.current();
        assert_eq!((d.player, d.kind), (g.them, DecisionKind::Priority));
        assert_eq!(index_of(&d, eat(theirs)).is_none(), banned);
    }
}
