//! "A spell that targets [something]" ([`Filter::Targets`]): a cast trigger's subject that
//! reads the spell's chosen targets as the spell becomes cast. CR 115.9b reads each target's
//! current state, and CR 115.9c counts the different objects and players chosen for "targets
//! only". Only a spell a player casts triggers it: not an opponent's spell for "you cast", not
//! an ability, and not a copy, which is not cast (see CR 707.10).

use vellum_card::effect::build::{gain_life, modify, sequence, target, you};
use vellum_card::{
    Ability, AbilityIx, Amount, CardDef, Cost, Duration, Effect, Face, Filter, Malformed,
    Modification, ObjectAbility, Objects, Players, Recipients, SpecIx, Subtype, SubtypeWords,
    Subtypes, TargetKind, TargetSpec, Trigger, Types,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

/// "+1/+1 until end of turn" for the `n`th target.
const fn pump(n: u8) -> Effect {
    modify(
        Objects::Target(SpecIx::new(n)),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    )
}

/// A 1/1: "Whenever you cast a spell that targets this creature, you gain 1 life."
static HEROIC: CardDef = card(
    "Test Heroic",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            vellum_card::prelude::targets_this(),
        ))
        .effect(&gain_life(you(), 1))]),
);

/// "Whenever you cast a spell that targets only a single creature you control, you gain 10
/// life." (Leyline of Resonance's subject.)
static LONE: CardDef = card(
    "Test Lone Target",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: vellum_card::prelude::creature_you_control(),
                }),
                only: true,
            },
        ))
        .effect(&gain_life(you(), 10))]),
);

/// A 2/2 with no abilities.
static BEAR: CardDef = card(
    "Test Bear",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2),
);

/// "Target creature gets +1/+1 until end of turn."
static PUMP: CardDef = card(
    "Test Pump",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&pump(0))]),
);

/// "Target creature gets +1/+1 until end of turn. Target creature gets +1/+1 until end of
/// turn." Two instances of "target", which may choose the same creature (see CR 115.3).
static TWIN: CardDef = card(
    "Test Twin Pump",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
            .effect(&sequence(&[pump(0), pump(1)]))]),
);

/// An Aura with "Enchant creature".
static AURA: CardDef = card(
    "Test Aura",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(SubtypeWords::new(Subtypes::of(&[Subtype::Aura])))
        .abilities(&[Ability::spell().targeting(&[TargetSpec::creature()])]),
);

/// "{T}: Target creature gets +1/+1 until end of turn."
static TAPPER: CardDef = card(
    "Test Tapper",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&pump(0))]),
);

/// "Copy target spell."
static COPY: CardDef = card(
    "Test Copy",
    &Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&Effect::CopySpell {
                spells: Objects::Target(SpecIx::new(0)),
                count: Amount::Fixed(1),
                except: None,
                new_targets: false,
            })]),
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &HEROIC, &LONE, &BEAR, &PUMP, &TWIN, &AURA, &TAPPER, &COPY,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Heroic"),
    (1, "Test Lone Target"),
    (2, "Test Bear"),
    (2, "Test Pump"),
    (2, "Test Twin Pump"),
    (1, "Test Aura"),
    (1, "Test Tapper"),
    (1, "Test Copy"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// Both players pass until the stack is empty.
fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

/// `player` casts `spell`, choosing `targets` in order where the game asks.
fn cast_at(g: &mut Game, spell: Slot, targets: &[Slot]) {
    g.pick(cast(spell));
    for &slot in targets {
        if g.current().kind == DecisionKind::Target {
            g.pick_object(slot);
        }
    }
}

/// My heroic creature, a Bear of mine, and the life I start with.
fn board(g: &mut Game) -> (Slot, Slot, i64) {
    let heroic = g.give(g.me, HEROIC.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    (heroic, bear, life(g, g.me))
}

#[test]
fn my_spell_that_targets_it_triggers_and_one_that_targets_another_does_not() {
    for on_it in [true, false] {
        let mut g = game();
        let (heroic, bear, start) = board(&mut g);
        let pump = g.give(g.me, PUMP.name, Zone::Hand);
        cast_at(&mut g, pump, &[if on_it { heroic } else { bear }]);
        assert_eq!(g.s.stack().len(), 1 + usize::from(on_it), "on it: {on_it}");
        settle(&mut g);
        assert_eq!(life(&g, g.me), start + i64::from(on_it), "on it: {on_it}");
    }
}

#[test]
fn an_opponents_spell_that_targets_it_does_not_trigger_a_you_cast_trigger() {
    let mut g = game();
    let (heroic, _, start) = board(&mut g);
    let them = g.them;
    g.main(them);
    let pump = g.give(them, PUMP.name, Zone::Hand);
    cast_at(&mut g, pump, &[heroic]);
    assert_eq!(g.s.stack().len(), 1, "no trigger");
    settle(&mut g);
    assert_eq!(life(&g, g.me), start);
}

#[test]
fn a_spell_with_two_targets_one_of_them_this_creature_triggers_once() {
    let mut g = game();
    let (heroic, bear, start) = board(&mut g);
    let twin = g.give(g.me, TWIN.name, Zone::Hand);
    cast_at(&mut g, twin, &[bear, heroic]);
    settle(&mut g);
    assert_eq!(life(&g, g.me), start + 1);
}

/// CR 115.9c: "If that number is one (even if the spell or ability targets that object or
/// player multiple times)". Two different creatures are two; one creature chosen twice is
/// one.
#[test]
fn targets_only_counts_the_different_objects_chosen() {
    for same in [false, true] {
        let mut g = game();
        let (heroic, bear, start) = board(&mut g);
        g.give(g.me, LONE.name, Zone::Battlefield);
        let twin = g.give(g.me, TWIN.name, Zone::Hand);
        cast_at(&mut g, twin, &[heroic, if same { heroic } else { bear }]);
        settle(&mut g);
        let lone = if same { 10 } else { 0 };
        assert_eq!(
            life(&g, g.me),
            start + 1 + lone,
            "the same creature: {same}"
        );
        if same {
            assert_eq!(g.s.power(&g.t, heroic).to_i64(), 3, "both pumps on it");
        }
    }
}

/// An Aura spell targets the creature it will enchant (see CR 303.4a), as it is cast.
#[test]
fn an_aura_spell_targets_as_it_is_cast_and_triggers() {
    let mut g = game();
    let (heroic, _, start) = board(&mut g);
    let aura = g.give(g.me, AURA.name, Zone::Hand);
    cast_at(&mut g, aura, &[heroic]);
    assert_eq!(g.s.stack().len(), 2, "the Aura and the trigger");
    settle(&mut g);
    assert_eq!(life(&g, g.me), start + 1);
    assert_eq!(g.s.object(aura).zone(), Zone::Battlefield);
}

#[test]
fn an_ability_that_targets_it_is_no_spell_cast() {
    let mut g = game();
    let (heroic, _, start) = board(&mut g);
    let tapper = g.give(g.me, TAPPER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: tapper,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    if g.current().kind == DecisionKind::Target {
        g.pick_object(heroic);
    }
    assert_eq!(g.s.stack().len(), 1, "no trigger");
    settle(&mut g);
    assert_eq!(life(&g, g.me), start);
    assert_eq!(g.s.power(&g.t, heroic).to_i64(), 2);
}

/// A copy of a spell is not cast (see CR 707.10), so the copy of a spell that targets the
/// creature does not trigger, though the spell it copies did.
#[test]
fn a_copy_of_a_spell_that_targets_it_does_not_trigger() {
    let mut g = game();
    let (heroic, bear, start) = board(&mut g);
    let pump = g.give(g.me, PUMP.name, Zone::Hand);
    cast_at(&mut g, pump, &[heroic]);
    // The heroic trigger resolves, leaving the spell to copy.
    g.pass_both();
    assert_eq!(life(&g, g.me), start + 1);
    let copy = g.give(g.me, COPY.name, Zone::Hand);
    // The spell is the copy spell's one legal target.
    cast_at(&mut g, copy, &[]);
    settle(&mut g);
    assert_eq!(life(&g, g.me), start + 1, "the copy triggered nothing");
    assert_eq!(
        g.s.power(&g.t, heroic).to_i64(),
        3,
        "the spell and its copy"
    );
    assert_eq!(g.s.power(&g.t, bear).to_i64(), 2);
}

/// The definition check refuses a "spell that targets" filter where nothing passes it the
/// source: in an effect, and as the subject of a trigger other than a cast trigger.
#[test]
fn the_check_refuses_targets_outside_a_spell_being_cast() {
    static IN_AN_EFFECT: CardDef = card(
        "Test Bad Effect",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::INSTANT)
            .abilities(
                &[
                    Ability::spell().effect(&vellum_card::effect::build::exile(Objects::All {
                        zone: Zone::Stack,
                        filter: vellum_card::prelude::targets_this(),
                    })),
                ],
            ),
    );
    static ENTERS: CardDef = card(
        "Test Bad Trigger",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&Trigger::leaves_graveyard(
                Players::You,
                vellum_card::prelude::targets_this(),
            ))
            .effect(&gain_life(you(), 1))]),
    );
    static TARGETED_PLAYER: CardDef = card(
        "Test Bad What",
        &Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::Targets {
                    what: &Recipients::Players(Players::EachPlayer),
                    only: false,
                },
            ))
            .effect(&gain_life(you(), 1))]),
    );
    assert_eq!(IN_AN_EFFECT.check(), Err(Malformed::SpellTargets));
    assert_eq!(ENTERS.check(), Err(Malformed::SpellTargets));
    assert_eq!(TARGETED_PLAYER.check(), Err(Malformed::SpellTargets));
    assert_eq!(HEROIC.check(), Ok(()));
    assert_eq!(LONE.check(), Ok(()));
}
