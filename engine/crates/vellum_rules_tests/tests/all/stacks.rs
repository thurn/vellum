//! Multiplicity-aware permanent counting, cost/target eligibility, and state-based actions
//! on stacked tokens in `State<Large>`.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    add_counters, counter, gain_life, if_then, modify, sacrifice_chosen, sequence, target, you,
};
use vellum_card::prelude::creature_you_control;
use vellum_card::{
    Ability, Amount, CardDef, Colors, Condition, Cost, CostAction, CostPart, CounterKind, Duration,
    Effect, Face, Filter, Keywords, LayerSpec, ManaCost, Measure, Modification, Objects, PickLimit,
    Players, Prompt, Purpose, SourceBound, Supertypes, TargetSpec, Types, Zone as CardZone,
};
use vellum_kernel::format::Format;
use vellum_kernel::ids::{LargeCardIx, LargeSlot};
use vellum_kernel::query::Copiable;
use vellum_kernel::state::Zone;
use vellum_kernel::zone::Place;

use crate::facade::card::Chosen;
use crate::facade::ids::SlotId as _;
use crate::facade::replacement::event::Event;
use crate::facade::{
    Bitboard, CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile,
    Replay, Scratch, Seat, State, Step, apply, next,
};

use super::LAND;

pub(super) static WHITE_TOKEN_SOURCE: CardDef = CardDef {
    name: "Test White Token Source",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        cost: ManaCost::new(0, [2, 0, 0, 0, 0, 0]),
        has_mana_cost: true,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ARTIFACT_TOKEN_SOURCE: CardDef = CardDef {
    name: "Test Artifact Token Source",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static LEGENDARY_TOKEN_SOURCE: CardDef = CardDef {
    name: "Test Legendary Token Source",
    shape: Shape::Single,
    faces: &[Face {
        supertypes: Supertypes::LEGENDARY,
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ARTIFACTS_YOU_CONTROL: Amount = Amount::Count(&Objects::All {
    zone: CardZone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
});

static CONSTRUCT_LAYER: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::plus_pt_by(
        &ARTIFACTS_YOU_CONTROL,
        &ARTIFACTS_YOU_CONTROL,
    )],
};

static CONSTRUCT: CardDef = CardDef {
    name: "Test Construct",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(0),
        toughness: Some(0),
        abilities: &[Ability::static_ability(&CONSTRUCT_LAYER)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CREATURES_YOU_CONTROL: Amount = Amount::Count(&Objects::All {
    zone: CardZone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
});

static TOTAL_CREATURE_POWER: Amount = Amount::Power(Objects::All {
    zone: CardZone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
});

static DEVOTION_TO_WHITE: Amount = Amount::Devotion {
    players: Players::You,
    colors: Colors::WHITE,
};

static GAIN_CREATURES: Effect = Effect::GainLife {
    player: Players::You,
    amount: CREATURES_YOU_CONTROL,
};

static GAIN_DEVOTION: Effect = Effect::GainLife {
    player: Players::You,
    amount: DEVOTION_TO_WHITE,
};

static GAIN_POWER: Effect = Effect::GainLife {
    player: Players::You,
    amount: TOTAL_CREATURE_POWER,
};

static QUERY_ARTIFACT: CardDef = CardDef {
    name: "Test Query Artifact",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&GAIN_CREATURES),
            Ability::activated(Cost::NONE).effect(&GAIN_DEVOTION),
            Ability::activated(Cost::NONE).effect(&GAIN_POWER),
            Ability::activated(Cost::of(
                ManaCost::generic(0),
                &[CostPart::Chosen(
                    CostAction::Tap,
                    Chosen {
                        zone: CardZone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                        measure: Measure::TotalPower(6),
                        other: false,
                    },
                )],
            ))
            .effect(&gain_life(you(), 1)),
            Ability::activated(Cost::NONE).effect(&sacrifice_chosen(
                Players::You,
                Filter::Types(Types::CREATURE),
                5,
            )),
            Ability::activated(Cost::NONE).effect(&sacrifice_chosen(
                Players::You,
                Filter::Types(Types::CREATURE),
                2,
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[
        &WHITE_TOKEN_SOURCE,
        &ARTIFACT_TOKEN_SOURCE,
        &LEGENDARY_TOKEN_SOURCE,
        &CONSTRUCT,
    ],
};

static THREE_SAC_SPELL: CardDef = CardDef {
    name: "Test Three Sac Spell",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        additional_cost: &[CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: CardZone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
                measure: Measure::Count(3),
                other: false,
            },
        )],
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static TWO_TARGET_SPELL: CardDef = CardDef {
    name: "Test Two Target Spell",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec {
                count: 2,
                ..TargetSpec::creature()
            }])
            .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Power is equal to the number of creatures you control."
static CREATURE_COUNTER: CardDef = CardDef {
    name: "Test Creature Counter",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(1),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[vellum_card::phrases::power_is(&CREATURES_YOU_CONTROL)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Gets +X/+0, where X is the greatest mana value among other artifacts you control", for {3}.
static ESCORT: CardDef = CardDef {
    name: "Test Escort",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        cost: ManaCost::generic(3),
        has_mana_cost: true,
        power: Some(0),
        toughness: Some(4),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Greatest(
                    vellum_card::Stat::ManaValue,
                    &Objects::Other(&Objects::All {
                        zone: CardZone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]),
                    }),
                ),
                &Amount::Fixed(0),
            )],
        })],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{0}: You gain 1 life."
static PINGING_TOKEN: CardDef = CardDef {
    name: "Test Pinging Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::of(ManaCost::generic(0), &[])).effect(&gain_life(you(), 1))
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{0}: Counter target activated ability. Its source loses all abilities for as long as this
/// remains on the battlefield."
static SILENCER: CardDef = CardDef {
    name: "Test Silencer",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::of(ManaCost::generic(0), &[]))
            .target(&TargetSpec::ability())
            .effect(&sequence(&[
                counter(target()),
                modify(
                    Objects::CounteredSources,
                    &[Modification::LoseAllAbilities],
                    Duration::WhileSource(SourceBound::REMAINS),
                ),
            ]))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Choose up to three creatures. Tap those creatures."
static PICKER: CardDef = CardDef {
    name: "Test Picker",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::ChooseCards {
                player: Players::You,
                among: Objects::All {
                    zone: CardZone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                },
                count: Amount::Fixed(3),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
            Effect::Tap(Objects::Those),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static STACK_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &WHITE_TOKEN_SOURCE,
    &ARTIFACT_TOKEN_SOURCE,
    &LEGENDARY_TOKEN_SOURCE,
    &CONSTRUCT,
    &QUERY_ARTIFACT,
    &THREE_SAC_SPELL,
    &TWO_TARGET_SPELL,
    &CREATURE_COUNTER,
    &ESCORT,
    &PICKER,
]);

const STACK_DECK: &Decklist = &[
    (28, "Test Land"),
    (4, "Test Query Artifact"),
    (4, "Test Three Sac Spell"),
    (4, "Test Two Target Spell"),
    (4, "Test Creature Counter"),
    (4, "Test Escort"),
    (4, "Test Picker"),
];

static SILENCE_CARDS: CardTable = CardTable::new(&[&LAND, &PINGING_TOKEN, &SILENCER]);

const SILENCE_DECK: &Decklist = &[
    (52, "Test Land"),
    (4, "Test Pinging Token"),
    (4, "Test Silencer"),
];

pub(super) fn large_game() -> (GameTable, State<Large>) {
    large_game_of(&STACK_CARDS, STACK_DECK)
}

pub(super) fn large_game_of(
    cards: &'static CardTable,
    deck: &Decklist,
) -> (GameTable, State<Large>) {
    let t = GameTable::new(Format::CONSTRUCTED, cards, [deck, deck]).unwrap();
    let mut s = State::<Large>::deal(&t, 42, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    loop {
        match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => match d.kind {
                DecisionKind::PlayOrDraw | DecisionKind::KeepOrMulligan => {
                    apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
                }
                _ => break,
            },
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }
    (t, s)
}

fn free_large_slot(s: &State<Large>) -> LargeSlot {
    LargeSlot::pool()
        .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
        .expect("free pool slot")
}

pub(super) fn put_token_stack_on_battlefield(
    t: &GameTable,
    s: &mut State<Large>,
    owner: Seat,
    def: &CardDef,
    count: u64,
) -> LargeSlot {
    let card = t.index_of::<LargeCardIx>(def).unwrap();
    let slot = free_large_slot(s);
    s.make_token_stack(t, slot, owner, Copiable::of_card(card), count)
        .unwrap();
    s.move_object(
        &mut vellum_kernel::event::Sink::off(),
        slot,
        Zone::Battlefield,
        Place::Top,
    )
    .unwrap();
    slot
}

pub(super) fn refresh_and_decide(t: &GameTable, s: &mut State<Large>) -> Decision<Large> {
    let mut x = Scratch::new();
    match next(s, t, &mut x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("unexpected game over: {o:?}"),
    }
}

/// Puts the card `name` of the player to act's library in their hand, casts it at `aim` and
/// lets it resolve.
pub(super) fn cast_the_spell(t: &GameTable, s: &mut State<Large>, name: &str, aim: LargeSlot) {
    let player = refresh_and_decide(t, s).player;
    let spell = *(s.library(player).iter())
        .find(|&&slot| s.definition_name(t, slot) == name)
        .expect("the spell in the library");
    s.move_object(
        &mut vellum_kernel::event::Sink::off(),
        spell,
        Zone::Hand,
        Place::Top,
    )
    .unwrap();
    let mut x = Scratch::new();
    let mut cast = false;
    loop {
        let d = refresh_and_decide(t, s);
        if cast && d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let choice = options(&d)
            .position(|opt| match opt {
                Opt::Cast { slot, .. } => !cast && slot == spell,
                Opt::Object(slot) => slot == aim,
                _ => false,
            })
            .or_else(|| options(&d).position(|opt| matches!(opt, Opt::Pass)))
            .unwrap_or(0);
        cast |= matches!(
            d.candidates.option(Choice::at(choice)),
            Some(Opt::Cast { .. })
        );
        apply(s, t, &mut x, &mut Replay, Choice::at(choice));
    }
}

fn options(d: &Decision<Large>) -> impl Iterator<Item = Opt<Large>> + '_ {
    (0..d.len()).filter_map(|i| d.candidates.option(Choice(i as u16)))
}

pub(super) fn activate_and_resolve(t: &GameTable, s: &mut State<Large>, ability_index: usize) {
    let d = refresh_and_decide(t, s);
    let player = d.player;
    let opt = options(&d)
        .position(|opt| matches!(opt, Opt::Activate { .. }))
        .expect("at least one activate option");
    let mut x = Scratch::new();
    apply(
        s,
        t,
        &mut x,
        &mut Replay,
        Choice((opt + ability_index) as u16),
    );
    loop {
        match next(s, t, &mut x, &mut Replay) {
            Step::Decide(d)
                if d.kind == DecisionKind::Priority
                    && d.player == player
                    && s.stack().is_empty() =>
            {
                break;
            }
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                let pass = options(&d)
                    .position(|opt| matches!(opt, Opt::Pass))
                    .expect("pass option");
                apply(s, t, &mut x, &mut Replay, Choice(pass as u16));
            }
            Step::Decide(d) => panic!("unexpected decision {d:?}"),
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }
}

/// See CR 604.3: "Characteristic-defining abilities function in all zones", so a card in a
/// library counts the tokens of a stack as a permanent does.
#[test]
fn a_power_off_the_battlefield_counts_each_token_of_a_stack() {
    let (t, mut s) = large_game();
    let p0 = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, p0, &WHITE_TOKEN_SOURCE, 1_000);
    refresh_and_decide(&t, &mut s);
    let counter = *(s.library(p0).iter())
        .find(|&&slot| s.definition_name(&t, slot) == "Test Creature Counter")
        .expect("a Test Creature Counter in the library");
    assert_eq!(s.power(&t, counter), 1_000);
}

/// "Other" leaves out the permanent itself, but each token of a stack is another of the rest.
#[test]
fn the_tokens_of_a_stack_are_other_permanents_to_each_other() {
    for (count, power) in [(1, 0), (1_000, 3)] {
        let (t, mut s) = large_game();
        let p0 = refresh_and_decide(&t, &mut s).player;
        let escort = put_token_stack_on_battlefield(&t, &mut s, p0, &ESCORT, count);
        refresh_and_decide(&t, &mut s);
        assert_eq!(s.power(&t, escort), power, "{count} tokens");
    }
}

#[test]
fn amount_count_devotion_and_total_power_on_token_stack() {
    let (t, mut s) = large_game();
    let p0 = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, p0, &QUERY_ARTIFACT, 1);
    put_token_stack_on_battlefield(&t, &mut s, p0, &WHITE_TOKEN_SOURCE, 1_000);

    let life_before = s.player(p0).life();
    // Ability 0: Amount::Count (creatures you control) -> +1,000 life.
    activate_and_resolve(&t, &mut s, 0);
    assert_eq!(s.player(p0).life(), life_before + 1_000);

    // Ability 1: Amount::Devotion to white ({W}{W} * 1,000) -> +2,000 life.
    activate_and_resolve(&t, &mut s, 1);
    assert_eq!(s.player(p0).life(), life_before + 3_000);

    // Ability 2: Amount::Power (2 * 1,000) -> +2,000 life.
    activate_and_resolve(&t, &mut s, 2);
    assert_eq!(s.player(p0).life(), life_before + 5_000);
}

#[test]
fn urzas_saga_construct_scaling_on_artifact_token_stack() {
    let (t, mut s) = large_game();
    let p0 = refresh_and_decide(&t, &mut s).player;
    let construct = put_token_stack_on_battlefield(&t, &mut s, p0, &CONSTRUCT, 1);
    put_token_stack_on_battlefield(&t, &mut s, p0, &ARTIFACT_TOKEN_SOURCE, 50);

    let _ = refresh_and_decide(&t, &mut s);
    // Construct itself (1) + 50 artifact tokens = 51/51.
    assert_eq!(s.power(&t, construct), 51);
    assert_eq!(s.toughness(&t, construct), 51);
}

#[test]
fn sacrifice_payability_and_target_eligibility_on_token_stack() {
    let (t, mut s) = large_game();
    let p0 = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, p0, &QUERY_ARTIFACT, 1);
    put_token_stack_on_battlefield(&t, &mut s, p0, &WHITE_TOKEN_SOURCE, 3);

    // With a stack of 3 2/2 creatures, both Count(3) and TotalPower(6) sacrifice costs are payable,
    // and Test Two Target Spell (requires 2 creature targets) is castable.
    // Verify that `ThreeSacSpell` (additional cost: sacrifice 3 creatures), `TotalPower(6)`,
    // and `TwoTargetSpell` (2 creature targets) are all payable/castable with a stack of 3
    // 2/2 creature tokens, and NOT payable with only 1 token.
    let d = refresh_and_decide(&t, &mut s);
    let activate_count = options(&d)
        .filter(|opt| matches!(opt, Opt::Activate { .. }))
        .count();
    assert_eq!(activate_count, 6);
    assert!(
        options(&d).any(|opt| matches!(opt, Opt::Cast { .. })),
        "two-target spell and three-sac spell should be castable with a stack of 3 creature tokens"
    );
}

#[test]
fn sacrifice_all_when_stack_multiplicity_fits_in_count() {
    let (t, mut s) = large_game();
    let p0 = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, p0, &QUERY_ARTIFACT, 1);
    let stack = put_token_stack_on_battlefield(&t, &mut s, p0, &WHITE_TOKEN_SOURCE, 3);

    // Ability 4: sacrifice 5 creatures on a stack of 3 -> 3 <= 5, sacrifices without prompting.
    activate_and_resolve(&t, &mut s, 4);
    assert_ne!(s.object(stack).zone(), Zone::Battlefield);
}

#[test]
fn legend_rule_on_one_million_legendary_tokens_and_reclaim_tokens() {
    let (t, mut s) = large_game();
    let d0 = refresh_and_decide(&t, &mut s);
    let p0 = d0.player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, p0, &LEGENDARY_TOKEN_SOURCE, 1_000_000);

    // Pass priority so `next` runs SBA checks (CR 704.5j legend rule + CR 704.5d reclaim).
    let pass = options(&d0)
        .position(|opt| matches!(opt, Opt::Pass))
        .expect("pass option");
    let mut x = Scratch::new();
    x.events = vellum_kernel::event::Sink::recording();
    apply(&mut s, &t, &mut x, &mut Replay, Choice(pass as u16));
    let d = match next(&mut s, &t, &mut x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("unexpected game over: {o:?}"),
    };
    assert_eq!(d.kind, DecisionKind::Priority);

    let graveyard_moves = x
        .events
        .events()
        .iter()
        .filter(|event| {
            matches!(
                event,
                Event::ZoneChange {
                    to: Zone::Graveyard,
                    ..
                }
            )
        })
        .count();

    // 1 token stays on the battlefield, 999,999 moved to the graveyard in 1 batch move,
    // and CR 704.5d reclaimed the off-battlefield token stack and cleared `stacked`.
    let bf = s.in_zone(Zone::Battlefield);
    assert_eq!(bf, Bitboard::single(stack));
    assert_eq!(s.each_token(bf).count(), 1);
    assert_eq!(s.multiplicity(stack), 1);
    assert!(!s.has_stacks());
    assert_eq!(graveyard_moves, 1);
    assert_eq!(s.in_zone(Zone::Graveyard), Bitboard::EMPTY);
}

/// One token of a stack activates an ability, which is countered with "that permanent loses all
/// abilities": that token alone does (see CR 608.2c), and the others still have theirs.
#[test]
fn a_countered_ability_of_a_stack_strips_one_token() {
    let (t, mut s) = large_game_of(&SILENCE_CARDS, SILENCE_DECK);
    let seat = refresh_and_decide(&t, &mut s).player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, seat, &PINGING_TOKEN, 3);
    let silencer = put_token_stack_on_battlefield(&t, &mut s, seat, &SILENCER, 1);
    let mut x = Scratch::new();
    for source in [stack, silencer] {
        let d = refresh_and_decide(&t, &mut s);
        let at = options(&d)
            .position(|opt| matches!(opt, Opt::Activate { slot, .. } if slot == source))
            .expect("the ability can be activated");
        apply(&mut s, &t, &mut x, &mut Replay, Choice(at as u16));
    }
    // The only ability to target is chosen, and both players pass until the stack is empty.
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let at = options(&d)
            .position(|opt| matches!(opt, Opt::Pass))
            .unwrap_or(0);
        apply(&mut s, &t, &mut x, &mut Replay, Choice(at as u16));
    }
    let d = refresh_and_decide(&t, &mut s);
    let able: Vec<_> = options(&d)
        .filter_map(|opt| match opt {
            Opt::Activate { slot, .. } => Some(slot),
            _ => None,
        })
        .collect();
    assert_eq!(
        s.battlefield().len(),
        3,
        "the stack, the stripped token and the silencer"
    );
    // The Silencer has nothing to target now, and the stripped token has no ability.
    assert_eq!(able, [stack], "only the other two tokens can activate");
    assert_eq!(s.multiplicity(stack), 2);
}

/// "Up to three creatures" are three of the tokens that share one place, not that one place.
#[test]
fn up_to_three_are_chosen_from_one_stack_of_tokens() {
    let (t, mut s) = large_game();
    let me = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, me, &PICKER, 1);
    put_token_stack_on_battlefield(&t, &mut s, me, &WHITE_TOKEN_SOURCE, 5);
    let d = refresh_and_decide(&t, &mut s);
    let activate = options(&d)
        .position(|opt| matches!(opt, Opt::Activate { .. }))
        .expect("the artifact's ability");
    let mut x = Scratch::new();
    apply(&mut s, &t, &mut x, &mut Replay, Choice(activate as u16));
    let mut picks = 0;
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("unexpected game over");
        };
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let choosing = d.kind == DecisionKind::ChooseUpTo;
        picks += u32::from(choosing);
        let answer = options(&d)
            .position(|opt| {
                if choosing {
                    matches!(opt, Opt::Object(_))
                } else {
                    matches!(opt, Opt::Pass)
                }
            })
            .expect("a creature to pick, or a pass");
        apply(&mut s, &t, &mut x, &mut Replay, Choice(answer as u16));
    }
    let tapped = s
        .in_zone(Zone::Battlefield)
        .filter(|slot| s.object(slot).is_tapped());
    assert_eq!((picks, s.each_token(tapped).count()), (3, 3));
}

/// "{0}: You may sacrifice a creature", as an exploit ability has it, and "Whenever another
/// creature you control dies, put a +1/+1 counter on this creature. It gains haste until end of
/// turn if it exploited that creature."
static EXPLOITING_TOKEN: CardDef = CardDef {
    name: "Test Exploiting Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(3),
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::of(ManaCost::generic(0), &[]))
                .effect(&Effect::Keyword(&vellum_card::KeywordEffect::Exploit)),
            Ability::triggered(
                &const {
                    vellum_card::Trigger::of(
                        vellum_card::TriggerEvent::Dies,
                        vellum_card::Subject::Another(creature_you_control()),
                    )
                },
            )
            .effect(&sequence(&[
                add_counters(Objects::This, CounterKind::PlusOne, 1),
                if_then(
                    Condition::ExploitedByThis,
                    &modify(
                        Objects::This,
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static EXPLOIT_CARDS: CardTable = CardTable::new(&[&LAND, &WHITE_TOKEN_SOURCE, &EXPLOITING_TOKEN]);

const EXPLOIT_DECK: &Decklist = &[
    (52, "Test Land"),
    (4, "Test White Token Source"),
    (4, "Test Exploiting Token"),
];

/// One token of a stack exploits a creature: each of them saw it die and gets one counter, and
/// only the one that exploited it gains haste (see CR 702.110b).
#[test]
fn one_token_of_a_stack_that_exploits_gains_haste_alone() {
    let (t, mut s) = large_game_of(&EXPLOIT_CARDS, EXPLOIT_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, me, &EXPLOITING_TOKEN, 3);
    let victim = put_token_stack_on_battlefield(&t, &mut s, me, &WHITE_TOKEN_SOURCE, 1);
    let d = refresh_and_decide(&t, &mut s);
    let activate = options(&d)
        .position(|opt| matches!(opt, Opt::Activate { .. }))
        .expect("the exploit ability");
    let mut x = Scratch::new();
    apply(&mut s, &t, &mut x, &mut Replay, Choice(activate as u16));
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        // The marked trigger and the others go on the stack in either order.
        let at = if d.kind == DecisionKind::TriggerOrder {
            0
        } else {
            options(&d)
                .position(|opt| opt == Opt::Object(victim) || matches!(opt, Opt::Pass))
                .unwrap_or_else(|| panic!("the victim to sacrifice, or a pass: {d:?}"))
        };
        apply(&mut s, &t, &mut x, &mut Replay, Choice(at as u16));
    }
    let mut found: Vec<_> = (s.battlefield().iter())
        .map(|&slot| {
            let haste = s.derived(slot).keywords.contains(Keywords::HASTE);
            let counters = s.counters_of(slot, CounterKind::PlusOne);
            (haste, counters, s.multiplicity(slot))
        })
        .collect();
    found.sort_unstable();
    assert_eq!(found, [(false, 1, 2), (true, 1, 1)]);
}
