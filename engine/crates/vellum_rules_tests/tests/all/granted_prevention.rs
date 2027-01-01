//! A replacement of damage by or to a creature that another object grants it ([CR 113.10]): "An
//! effect that adds an ability will state that the object “gains” or “has” that ability, or
//! similar." It applies while the creature has it, to all of the damage dealt at one time, and
//! after "If this creature would deal damage to a player, prevent that damage" both players draw
//! half as many cards ([CR 615.5]).
//!
//! [CR 113.10]: https://yawgatog.com/resources/magic-rules/#R11310
//! [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155

use vellum_card::DamageInstruction;
use vellum_card::effect::build::{change_rule, fight};
use vellum_card::phrases::creature_you_control;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Comparison, Condition, Cost, Duration, Effect, Face, Filter,
    Governed, Keywords, LayerSpec, Modification, Objects, PlayerRules, Players, RuleChange,
    TargetSpec, Trigger, Types, When, Zone as CardZone, card, target, this,
};
use vellum_card::{DamageMatch, Recipients, Replaced, Replacement, Rewrite};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::Game;
use super::events::resolve_all;
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{Recipient, ReplacementKind};
use crate::facade::state::Zone;
use crate::facade::table::{Capability, TableError};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, GameTable, Opt, Profile, TurnStep};

const fn creature(power: i8, toughness: i8) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(power, toughness)
}

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face::EMPTY.types(Types::ENCHANTMENT).abilities(abilities)
}

const YOUR_CREATURES: Objects = Objects::All {
    zone: CardZone::Battlefield,
    filter: creature_you_control(),
};

/// "Prevent all damage that would be dealt to this creature."
const PREVENT_TO_THIS: Ability = Ability::replacing(&Replacement {
    replaces: Replaced::Damage(&DamageMatch {
        to: Some(Recipients::Permanents(Objects::This)),
        ..DamageMatch::ANY
    }),
    rewrite: Rewrite::PreventAll,
});

/// "Have [the face's first grant]."
const FIRST_GRANT: &[Modification] = &[Modification::grant(0)];

/// "As long as you have `life` or more life, creatures you control have 'Prevent all damage that
/// would be dealt to this creature.'"
const fn sheltered_from(life: u8) -> LayerSpec {
    LayerSpec {
        affected: YOUR_CREATURES,
        condition: Some(Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(life),
        )),
        modifications: FIRST_GRANT,
    }
}
const FROM_20: LayerSpec = sheltered_from(20);
const FROM_22: LayerSpec = sheltered_from(22);
static SHELTERED: [Ability; 1] = [Ability::static_ability(&FROM_20)];
static HIGH_SHELTERED: [Ability; 1] = [Ability::static_ability(&FROM_22)];
static SHELTER: CardDef = card(
    "Test Shelter",
    &[enchantment(&SHELTERED).grants(&[PREVENT_TO_THIS])],
);
static HIGH_SHELTER: CardDef = card(
    "Test High Shelter",
    &[enchantment(&HIGH_SHELTERED).grants(&[PREVENT_TO_THIS])],
);
/// "Creatures you control have 'If this creature would deal damage to a player, prevent that
/// damage. This creature's controller and that player each draw half that many cards, rounded
/// down.'"
static ACADEMY: CardDef = card(
    "Test Academy",
    &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: YOUR_CREATURES,
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::replacing(
        &Replacement::prevents_damage_and_both_draw_half(&DamageMatch {
            source: Filter::OneOf(&Objects::This),
            to: Some(Recipients::Players(Players::EachPlayer)),
            combat: None,
        }),
    )])],
);
/// "Creatures lose all abilities."
static HUSH: CardDef = card(
    "Test Hush",
    &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: CardZone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        },
        condition: None,
        modifications: &[Modification::LoseAllAbilities],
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
/// "Prevent all damage that would be dealt to you."
static CHASM: CardDef = card(
    "Test Chasm",
    &[enchantment(&[Ability::replacing(
        &Replacement::prevents_damage_to(Players::You),
    )])],
);
/// "You have protection from everything."
const PROTECTED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::PROTECTION_FROM_EVERYTHING),
    when: When::AsUsual,
};
static WARD: CardDef = card(
    "Test Ward",
    &[enchantment(&[Ability::rule_change(&PROTECTED)])],
);
/// "{0}: You gain protection from everything until your next turn."
static VOW: CardDef = card(
    "Test Vow",
    &[enchantment(&[Ability::activated(Cost::NONE).effect(
        &change_rule(&PROTECTED, Duration::UntilYourNextTurn),
    )])],
);
/// "Enchanted creature has double strike as long as it's an enchantment. Otherwise, prevent all
/// damage that would be dealt by enchanted creature."
const IS_ENCHANTMENT: Condition =
    Condition::Is(Objects::AttachedTo, Filter::Types(Types::ENCHANTMENT));
const NOT_ENCHANTMENT: Condition = Condition::Not(&IS_ENCHANTMENT);
static ARMAMENT: CardDef = card(
    "Test Armament",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: vellum_card::SubtypeWords::new(vellum_card::Subtypes::of(&[
            vellum_card::Subtype::Aura,
        ])),
        abilities: &[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: Some(IS_ENCHANTMENT),
                modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
            }),
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::PreventDamageBy {
                    combat_only: false,
                    source: Filter::OneOf(&Objects::AttachedTo),
                },
                when: When::AsUsual,
            })
            .only_if(&NOT_ENCHANTMENT),
        ],
        ..Face::EMPTY
    }],
);
static ENCHANTMENT_BEAR: CardDef = card(
    "Test Enchantment Bear",
    &[Face {
        types: Types::ENCHANTMENT.union(Types::CREATURE),
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
);
/// "All permanents are enchantments in addition to their other types."
static ENCHANTED_WORLD: CardDef = card(
    "Test Enchanted World",
    &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: CardZone::Battlefield,
            filter: Filter::Any,
        },
        condition: None,
        modifications: &[Modification::AddTypes(Types::ENCHANTMENT)],
    })])],
);
/// "Creatures become creatures (losing other card types)."
static STRIP_ENCHANTMENT: CardDef = card(
    "Test Strip Enchantment",
    &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: CardZone::Battlefield,
            filter: Filter::Types(Types::CREATURE),
        },
        condition: None,
        modifications: &[Modification::SetTypes(Types::CREATURE)],
    })])],
);

static BEAR: CardDef = card("Test Bear", &[creature(2, 2)]);
static OGRE: CardDef = card("Test Ogre", &[creature(5, 5)]);
/// A 2/6 with lifelink and "{0}: This creature fights target creature."
static HEALER: CardDef = card(
    "Test Healer",
    &[creature(2, 6)
        .keywords(Keywords::LIFELINK)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&fight(this(), target()))])],
);

/// "{0}: Each creature you control deals damage equal to its power to target creature."
static VOLLEY: CardDef = card(
    "Test Volley",
    &[enchantment(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(
            DamageInstruction::DealDamageFrom {
                from: YOUR_CREATURES,
                to: &Recipients::Permanents(target()),
                amount: Amount::Power(YOUR_CREATURES),
            },
        ))])],
);
/// "Whenever a creature is dealt excess noncombat damage, you gain that much life."
static TALLY: CardDef = card(
    "Test Tally",
    &[enchantment(&[Ability::triggered(
        &Trigger::a_creature_dealt_excess_noncombat_damage(Filter::Types(Types::CREATURE)),
    )
    .effect(&Effect::GainLife {
        player: Players::You,
        amount: Amount::Carried,
    })])],
);

static CARDS: CardTable = CardTable::new(&[
    &VOLLEY,
    &TALLY,
    &LAND,
    &SHELTER,
    &HIGH_SHELTER,
    &ACADEMY,
    &HUSH,
    &UNPREVENTABLE,
    &CHASM,
    &WARD,
    &VOW,
    &BEAR,
    &OGRE,
    &HEALER,
]);
const DECK: &Decklist = &[
    (24, LAND.name),
    (1, VOLLEY.name),
    (1, TALLY.name),
    (1, SHELTER.name),
    (1, HIGH_SHELTER.name),
    (1, ACADEMY.name),
    (1, HUSH.name),
    (1, UNPREVENTABLE.name),
    (1, CHASM.name),
    (1, WARD.name),
    (1, VOW.name),
    (4, BEAR.name),
    (2, OGRE.name),
    (1, HEALER.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

/// Deals `amount` damage from `source` to `to` outside combat and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) -> u8 {
    refresh(g);
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let dealt = crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap();
    refresh(g);
    dealt
}

fn deal_to(g: &mut Game, source: Slot, to: Slot, amount: u8) -> u8 {
    let to = Recipient::Permanent(g.s.object_ref(to));
    deal(g, source, to, amount)
}

fn replaces_damage(g: &mut Game) -> bool {
    refresh(g);
    (g.s.replacing().expect("fresh layers")).replaces(ReplacementKind::Damage)
}

fn hands(g: &Game) -> (usize, usize) {
    let hand = |player| g.s.hand_by_definition(player).as_slice().len();
    (hand(g.me), hand(g.them))
}

#[test]
fn a_creature_has_the_prevention_only_while_it_is_granted() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let other = g.give(g.them, BEAR.name, Zone::Battlefield);
    assert!(!replaces_damage(&mut g));
    g.give(g.me, SHELTER.name, Zone::Battlefield);
    assert!(replaces_damage(&mut g));
    assert_eq!(deal_to(&mut g, other, bear, 1), 0);
    assert_eq!(deal_to(&mut g, bear, other, 1), 1, "not theirs");
    let me = Recipient::Player(g.me);
    assert_eq!(deal(&mut g, other, me, 1), 1);
    assert!(!replaces_damage(&mut g), "19 life");
    assert_eq!(deal_to(&mut g, other, bear, 1), 1);
}

/// See CR 613.7: of an effect that grants the ability and one that removes all abilities, the
/// later one says whether the creature has it.
#[test]
fn a_later_loss_of_abilities_ends_the_prevention_and_an_earlier_one_does_not() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let other = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.give(g.me, HUSH.name, Zone::Battlefield);
    g.give(g.me, SHELTER.name, Zone::Battlefield);
    assert_eq!(deal_to(&mut g, other, bear, 1), 0);

    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let other = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.give(g.me, SHELTER.name, Zone::Battlefield);
    g.give(g.me, HUSH.name, Zone::Battlefield);
    assert!(!replaces_damage(&mut g));
    assert_eq!(deal_to(&mut g, other, bear, 1), 1);
}

#[test]
fn unpreventable_damage_is_dealt_to_a_creature_with_the_prevention() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let other = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.give(g.me, SHELTER.name, Zone::Battlefield);
    g.give(g.me, UNPREVENTABLE.name, Zone::Battlefield);
    assert_eq!(deal_to(&mut g, other, bear, 1), 1);
}

/// Plays the combat of the player whose turn it is: `attackers` attack, and `block` names the one
/// blocker and what it blocks. Every other question takes its first answer.
fn combat(g: &mut Game, attackers: &[Slot], block: Option<(Slot, Slot)>) {
    let (mut attacking, mut blocking) = (attackers.iter(), block);
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain && g.s.stack().is_empty() {
            return;
        }
        match d.kind {
            DecisionKind::Attacker => match attacking.next() {
                Some(&attacker) => g.pick(Opt::attack(attacker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::Blocker => match blocking {
                Some((blocker, _)) => g.pick(Opt::Block(blocker)),
                None => g.pick(Opt::Done),
            },
            DecisionKind::BlockTarget => {
                let (_, attacker) = blocking.take().expect("a blocker");
                g.pick_object(attacker);
            }
            _ => g.choose(Choice(0)),
        }
    }
}

/// The unblocked Ogre's damage takes the player below 20 life, and the Bear's damage to its
/// blocker is dealt at the same time, while the player still had 20. So of two Bears that fight
/// only the attacker dies.
#[test]
fn combat_damage_is_prevented_by_what_the_creature_had_before_any_was_dealt() {
    let mut g = game();
    g.at(g.them, TurnStep::BeginningOfCombat);
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.give(g.me, SHELTER.name, Zone::Battlefield);
    let blocker = g.give(g.me, BEAR.name, Zone::Battlefield);
    refresh(&mut g);
    combat(&mut g, &[ogre, bear], Some((blocker, bear)));
    assert_eq!(g.s.player(g.me).life(), 15);
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(blocker).zone(), Zone::Battlefield);
}

/// Lifelink's life comes of the damage, so the damage dealt to its source at the same time is
/// dealt while the player still had 20.
#[test]
fn life_gained_from_a_fight_does_not_prevent_the_damage_of_that_fight() {
    let mut g = game();
    g.main(g.me);
    g.give(g.me, HIGH_SHELTER.name, Zone::Battlefield);
    let healer = g.give(g.me, HEALER.name, Zone::Battlefield);
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    refresh(&mut g);
    g.pick(Opt::Activate {
        slot: healer,
        ability: ObjectAbility::own(0),
    });
    g.pick_object(ogre);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 22);
    assert_eq!(g.s.object(healer).damage(), 5);
    assert_eq!(g.s.object(ogre).damage(), 2);
    assert!(replaces_damage(&mut g));
}

/// Two Ogres together deal 10 damage to a creature with toughness 6, so 4 of it is excess (see
/// CR 120.10), though none of it is marked before all of it is replaced.
#[test]
fn excess_damage_of_several_sources_is_counted_as_each_deals_its_own() {
    let mut g = game();
    g.main(g.me);
    let volley = g.give(g.me, VOLLEY.name, Zone::Battlefield);
    g.give(g.me, TALLY.name, Zone::Battlefield);
    g.give(g.me, OGRE.name, Zone::Battlefield);
    g.give(g.me, OGRE.name, Zone::Battlefield);
    let healer = g.give(g.them, HEALER.name, Zone::Battlefield);
    refresh(&mut g);
    g.pick(Opt::Activate {
        slot: volley,
        ability: ObjectAbility::own(0),
    });
    g.pick_object(healer);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(healer).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).life(), 24);
}

#[test]
fn both_players_draw_half_of_the_damage_rounded_down() {
    let mut g = game();
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    g.give(g.me, ACADEMY.name, Zone::Battlefield);
    let (mine, theirs) = hands(&g);
    let them = Recipient::Player(g.them);
    assert_eq!(deal(&mut g, ogre, them, 5), 0);
    assert_eq!(hands(&g), (mine + 2, theirs + 2));
    assert_eq!(deal(&mut g, ogre, them, 1), 0, "one damage draws nothing");
    assert_eq!(hands(&g), (mine + 2, theirs + 2));
    assert_eq!(g.s.player(g.them).life(), 20);
}

#[test]
fn a_controller_dealt_the_damage_draws_twice() {
    let mut g = game();
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    g.give(g.me, ACADEMY.name, Zone::Battlefield);
    let (mine, theirs) = hands(&g);
    let me = Recipient::Player(g.me);
    assert_eq!(deal(&mut g, ogre, me, 5), 0);
    assert_eq!(hands(&g), (mine + 4, theirs));
}

/// See CR 615.12: "Those effects won’t prevent any damage, but any additional effects they have
/// will take place."
#[test]
fn unpreventable_damage_is_dealt_and_both_players_draw() {
    let mut g = game();
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    g.give(g.me, ACADEMY.name, Zone::Battlefield);
    g.give(g.me, UNPREVENTABLE.name, Zone::Battlefield);
    let (mine, theirs) = hands(&g);
    let them = Recipient::Player(g.them);
    assert_eq!(deal(&mut g, ogre, them, 4), 4);
    assert_eq!(hands(&g), (mine + 2, theirs + 2));
}

/// The player dealt the damage chooses which of two effects prevents it (see CR 616.1), since
/// only one of them has the players draw.
#[test]
fn the_damaged_player_chooses_between_preventing_and_drawing() {
    for drawing in [true, false] {
        choose_prevention(CHASM.name, drawing);
    }
}

/// Protection prevents the damage too (see CR 702.16j), so it is offered, shown by the permanent
/// that gives it or by the card of the effect that did.
#[test]
fn a_protected_player_chooses_between_protection_and_drawing() {
    for protection in [WARD.name, VOW.name] {
        for drawing in [true, false] {
            choose_prevention(protection, drawing);
        }
    }
}

/// Attacks with an Ogre that draws instead into a player for whom the permanent `preventer`
/// prevents the damage, and has that player choose.
fn choose_prevention(preventer: &str, drawing: bool) {
    let mut g = game();
    g.main(g.them);
    let preventer_slot = g.give(g.them, preventer, Zone::Battlefield);
    refresh(&mut g);
    if preventer == VOW.name {
        g.pick(Opt::Activate {
            slot: preventer_slot,
            ability: ObjectAbility::own(0),
        });
        resolve_all(&g.t, &mut g.s, &mut g.x);
    }
    g.at(g.me, TurnStep::BeginningOfCombat);
    let ogre = g.give(g.me, OGRE.name, Zone::Battlefield);
    g.give(g.me, ACADEMY.name, Zone::Battlefield);
    refresh(&mut g);
    let (mine, _) = hands(&g);
    loop {
        let d = g.decide();
        assert_ne!(g.s.turn().step(), TurnStep::PostcombatMain, "never asked");
        match d.kind {
            DecisionKind::Attacker if g.s.object(ogre).is_attacking() => g.pick(Opt::Done),
            DecisionKind::Attacker => g.pick(Opt::attack(ogre)),
            DecisionKind::ChooseObject => {
                assert_eq!(d.player, g.them);
                g.pick(Opt::Object(if drawing { ogre } else { preventer_slot }));
                break;
            }
            _ => g.choose(Choice(0)),
        }
    }
    let drawn = if drawing { 2 } else { 0 };
    // The turn may have passed to the other player, who then drew a card for it.
    assert_eq!(hands(&g).0, mine + drawn);
    assert_eq!(g.s.player(g.them).life(), 20);
}

/// What a permanent is granted is read for damage only in a game whose cards grant such an ability.
#[test]
fn only_a_game_with_the_grant_reads_for_it() {
    static PLAIN: CardTable = CardTable::new(&[&LAND, &BEAR, &CHASM]);
    let with = game();
    assert!(with.t.can(Capability::GrantsDamageReplacement));
    assert!((with.t.replaces_any()).replaces(ReplacementKind::Damage));
    let deck: &Decklist = &[(24, LAND.name), (4, BEAR.name), (1, CHASM.name)];
    let without = Game::with(&PLAIN, deck, Profile::EXACT);
    assert!(!without.t.can(Capability::GrantsDamageReplacement));
}

/// A granted replacement of anything but the permanent's own damage, or under a condition of its
/// own, would not be found, so its card is refused.
#[test]
fn a_table_refuses_other_granted_replacements() {
    static YOUR_TURN: Condition = Condition::TurnOf(Players::You);
    static GRANTS: [[Ability; 1]; 3] = [
        [Ability::replacing(&Replacement::prevents_damage_to(
            Players::You,
        ))],
        [Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch::ANY),
            rewrite: Rewrite::Multiply(2),
        })],
        [PREVENT_TO_THIS.only_if(&YOUR_TURN)],
    ];
    for grants in &GRANTS {
        let faces = Box::leak(Box::new([enchantment(&SHELTERED).grants(grants)]));
        let def: &'static CardDef = Box::leak(Box::new(card("Test Other Shelter", faces)));
        let cards = Box::leak(Box::new(CardTable::new(Box::leak(Box::new([def])))));
        let deck: &Decklist = &[(1, "Test Other Shelter")];
        assert_eq!(
            GameTable::new(Format::CONSTRUCTED, cards, [deck, deck]).err(),
            Some(TableError::Granted {
                card: "Test Other Shelter"
            }),
        );
    }
}

fn attack_unblocked(g: &mut Game, attacker: Slot) {
    g.at(g.me, TurnStep::BeginningOfCombat);
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        match d.kind {
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker if g.s.object(attacker).is_attacking() => g.pick(Opt::Done),
            DecisionKind::Attacker => g.pick(Opt::attack(attacker)),
            DecisionKind::Blocker => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
}

/// Conditional `Governed::PreventDamageBy` (`When::AsUsual`) prevents all damage dealt by a
/// non-enchantment enchanted creature (to players and creatures, even with two Auras), switches
/// dynamically when the creature's types change in either direction, and yields to "damage can't
/// be prevented".
#[test]
fn conditional_prevent_damage_by_tracks_enchantment_type_changes() {
    static CARDS: CardTable = CardTable::new(&[
        &LAND,
        &BEAR,
        &ENCHANTMENT_BEAR,
        &ARMAMENT,
        &ENCHANTED_WORLD,
        &STRIP_ENCHANTMENT,
        &UNPREVENTABLE,
        &HEALER,
    ]);
    const DECK: &[(u8, &str)] = &[
        (22, LAND.name),
        (2, BEAR.name),
        (2, ENCHANTMENT_BEAR.name),
        (4, ARMAMENT.name),
        (2, ENCHANTED_WORLD.name),
        (2, STRIP_ENCHANTMENT.name),
        (2, UNPREVENTABLE.name),
        (2, HEALER.name),
    ];

    // 1. Non-enchantment creature with two Armaments deals 0 combat damage to player and 0
    // noncombat damage in a fight; once it becomes an enchantment, it gains double strike and
    // deals full damage.
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let aura1 = g.give(g.me, ARMAMENT.name, Zone::Battlefield);
    let aura2 = g.give(g.me, ARMAMENT.name, Zone::Battlefield);
    g.s.board().attach(aura1, bear);
    g.s.board().attach(aura2, bear);
    let healer = g.give(g.them, HEALER.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(!g.s.keywords(&g.t, bear).contains(Keywords::DOUBLE_STRIKE));

    attack_unblocked(&mut g, bear);
    assert_eq!(g.s.player(g.them).life(), 20, "combat damage prevented");

    // Noncombat fight damage from bear to healer is also prevented (healer takes 0).
    g.main(g.them);
    g.pick(Opt::Activate {
        slot: healer,
        ability: ObjectAbility::own(0),
    });
    g.pick_object(bear);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(healer).damage(), 0, "fight damage prevented");

    // 2. Becoming an enchantment grants double strike and stops prevention.
    let bear2 = g.give(g.me, BEAR.name, Zone::Battlefield);
    let aura3 = g.give(g.me, ARMAMENT.name, Zone::Battlefield);
    g.s.board().attach(aura3, bear2);
    g.give(g.me, ENCHANTED_WORLD.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(g.s.keywords(&g.t, bear2).contains(Keywords::DOUBLE_STRIKE));
    let life_before = g.s.player(g.them).life();
    attack_unblocked(&mut g, bear2);
    assert_eq!(
        g.s.player(g.them).life(),
        life_before - 4,
        "double strike deals 2 + 2 = 4"
    );

    // 3. Losing enchantment type revokes double strike and prevents damage.
    let mut g2 = Game::with(&CARDS, DECK, Profile::EXACT);
    let ebear = g2.give(g2.me, ENCHANTMENT_BEAR.name, Zone::Battlefield);
    let aura = g2.give(g2.me, ARMAMENT.name, Zone::Battlefield);
    g2.s.board().attach(aura, ebear);
    refresh(&mut g2);
    assert!(
        g2.s.keywords(&g2.t, ebear)
            .contains(Keywords::DOUBLE_STRIKE)
    );
    g2.give(g2.me, STRIP_ENCHANTMENT.name, Zone::Battlefield);
    refresh(&mut g2);
    assert!(
        !g2.s
            .keywords(&g2.t, ebear)
            .contains(Keywords::DOUBLE_STRIKE)
    );
    attack_unblocked(&mut g2, ebear);
    assert_eq!(
        g2.s.player(g2.them).life(),
        20,
        "damage prevented after losing enchantment"
    );

    // 4. Unpreventable damage overrides the static prevention.
    g2.s.board().set_tapped(ebear, false);
    g2.give(g2.me, UNPREVENTABLE.name, Zone::Battlefield);
    refresh(&mut g2);
    attack_unblocked(&mut g2, ebear);
    assert_eq!(
        g2.s.player(g2.them).life(),
        18,
        "unpreventable damage dealt"
    );
}
