//! Abilities that read back the value their permanent chose as it entered
//! (`Filter::Chosen`), and other permanents entering with additional counters
//! (`Replacement::others_enter_with_counters`), with test-only cards ([CR 607.2d]): "If an
//! object has an ability printed on it that causes a player to 'choose a [value]' and an
//! ability printed on it that refers to 'the chosen [value],' ... those abilities are linked."
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d

use vellum_card::effect::build::{add_counters, dig, may_reveal_into_hand, this};
use vellum_card::{
    Amount, Choose, ChosenKind, Colors, CounterKind, Filter, Keywords, LayerSpec, LibraryOrder,
    Modification, Objects, Players, Subject, Subtype, SubtypeWord, Subtypes, Taken, Trigger,
    TriggerEvent, Zone as CardZone,
};
use vellum_kernel::chosen::ChosenValue;

use crate::facade::card::{Ability, CardDef, Face, Replacement, SubtypeWords, Types};
use crate::facade::scratch::Scratch;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, DecisionKind, GameTable, Opt, Profile, Replay, Seat, Slot, State, apply,
};
use vellum_kernel::format::Format;

use super::begin;
use super::cast::{cast, index_of};
use super::chosen::{decide, to_hand};

const CREATURES_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

/// "As this artifact enters, choose a creature type. Each other creature you control of the
/// chosen type enters with an additional +1/+1 counter on it.", as Metallic Mimic says.
static MIMIC: CardDef = CardDef {
    name: "Test Mimic",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
            Ability::replacing(&Replacement::others_enter_with_counters(
                &Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]),
                CounterKind::PlusOne,
                &Amount::Fixed(1),
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "As this artifact enters, choose a color. Creatures you control of the chosen color get
/// +1/+0.", as Heraldic Banner's first two abilities say.
static BANNER: CardDef = CardDef {
    name: "Test Banner",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::All {
                    zone: CardZone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Chosen(ChosenKind::Color),
                    ]),
                },
                condition: None,
                modifications: &[Modification::ModifyPt(1, 0)],
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "As this artifact enters, choose a creature type. Whenever a creature of the chosen type
/// enters, put a +1/+1 counter on this artifact. Whenever a creature of the chosen type dies, put
/// two charge counters on this artifact.", as Bloodline Pretender and Species Specialist watch.
static WATCHER: CardDef = CardDef {
    name: "Test Watcher",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
            Ability::triggered(&Trigger::of(TriggerEvent::Enters, CREATURE_OF_THE_TYPE))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
            Ability::triggered(&Trigger::of(TriggerEvent::Dies, CREATURE_OF_THE_TYPE))
                .effect(&add_counters(this(), CounterKind::Charge, 2)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

const CREATURE_OF_THE_TYPE: Subject = Subject::A(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Chosen(ChosenKind::CreatureType),
]));

/// "Creatures you control are Goblins in addition to their other types."
static GOBLIN_MAKER: CardDef = CardDef {
    name: "Test Goblin Maker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: CardZone::Battlefield,
                filter: CREATURES_YOU_CONTROL,
            },
            condition: None,
            modifications: &[Modification::AddSubtypeWord(SubtypeWord::new(
                Subtype::Goblin,
            ))],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static GOBLIN_FACE: [Face; 1] = [Face {
    types: Types::CREATURE,
    subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Goblin])),
    colors: Colors::RED,
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
}];

static BEAR_FACE: [Face; 1] = [Face {
    types: Types::CREATURE,
    subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Bear])),
    colors: Colors::GREEN,
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
}];

static SHIFTER_FACE: [Face; 1] = [Face {
    types: Types::CREATURE,
    // Changeling's every creature type is on the face, as the card build writes it.
    subtypes: SubtypeWords::new(Subtypes::every(Types::CREATURE)),
    keywords: Keywords::CHANGELING,
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
}];

static GOBLIN: CardDef = CardDef {
    name: "Test Red Goblin",
    shape: vellum_card::definition::Shape::Single,
    faces: &GOBLIN_FACE,
    tokens: &[],
};

static BEAR: CardDef = CardDef {
    name: "Test Green Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &BEAR_FACE,
    tokens: &[],
};

/// A changeling: every creature type.
static SHIFTER: CardDef = CardDef {
    name: "Test Changeling",
    shape: vellum_card::definition::Shape::Single,
    faces: &SHIFTER_FACE,
    tokens: &[],
};

static LAND: CardDef = CardDef {
    name: "Test Filler Land",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &MIMIC,
    &BANNER,
    &WATCHER,
    &GOBLIN_MAKER,
    &GOBLIN,
    &BEAR,
    &SHIFTER,
    &LAND,
]);

const DECK: &[(u8, &str)] = &[
    (2, "Test Mimic"),
    (2, "Test Banner"),
    (2, "Test Watcher"),
    (2, "Test Goblin Maker"),
    (4, "Test Red Goblin"),
    (4, "Test Green Bear"),
    (4, "Test Changeling"),
    (20, "Test Filler Land"),
];

/// A game in the starting player's first main phase, with that player.
fn game() -> (GameTable, State, Seat, Scratch) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let p = s.turn().starting_player();
    (t, s, p, Scratch::new())
}

/// Casts the free spell `name` from `player`'s library by way of their hand, answers the
/// value it chooses as it enters with `value` if it asks, and passes until it has resolved.
fn resolve(
    t: &GameTable,
    s: &mut State,
    x: &mut Scratch,
    player: Seat,
    name: &str,
    value: Option<ChosenValue>,
) -> Slot {
    let slot = to_hand(t, s, player, name);
    let d = decide(t, s, x, &mut Replay);
    apply(
        s,
        t,
        x,
        &mut Replay,
        index_of(&d, cast(slot)).expect("castable"),
    );
    loop {
        let d = decide(t, s, x, &mut Replay);
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            return slot;
        }
        let choice = match (d.kind, value) {
            (DecisionKind::Priority, _) => index_of(&d, Opt::Pass).unwrap(),
            (_, Some(value)) => index_of(&d, Opt::numbered(value.number())).unwrap(),
            (kind, None) => panic!("an unexpected {kind:?} decision"),
        };
        apply(s, t, x, &mut Replay, choice);
    }
}

/// The game's number for the Goblin creature type, as a chosen value.
fn goblin(t: &GameTable) -> ChosenValue {
    let (n, _) = (t.subtypes().creature_types())
        .find(|&(_, subtype)| subtype == Subtype::Goblin)
        .unwrap();
    ChosenValue::CreatureType(Some(n))
}

/// The +1/+1 counters on the permanent in `slot`.
fn counters(s: &State, slot: Slot) -> u32 {
    u32::from(s.counters_of(slot, CounterKind::PlusOne))
}

/// With Goblin chosen, an entering Goblin and an entering changeling each get the
/// additional counter, and a Bear gets none.
#[test]
fn a_changeling_has_the_chosen_creature_type() {
    let (t, mut s, p, mut x) = game();
    let mimic = resolve(&t, &mut s, &mut x, p, "Test Mimic", Some(goblin(&t)));
    assert_eq!(s.chosen(mimic), Some(goblin(&t)));
    let red = resolve(&t, &mut s, &mut x, p, "Test Red Goblin", None);
    let shifter = resolve(&t, &mut s, &mut x, p, "Test Changeling", None);
    let bear = resolve(&t, &mut s, &mut x, p, "Test Green Bear", None);
    assert_eq!(
        [counters(&s, red), counters(&s, shifter), counters(&s, bear)],
        [1, 1, 0]
    );
    assert_eq!(counters(&s, mimic), 0, "not its own ability's");
}

/// The replacement reads the entering creature as it would exist on the battlefield (see
/// CR 614.12): a Bear that an effect would make a Goblin there gets the counter.
#[test]
fn an_entering_creature_is_read_with_the_types_it_would_have() {
    let (t, mut s, p, mut x) = game();
    resolve(&t, &mut s, &mut x, p, "Test Mimic", Some(goblin(&t)));
    resolve(&t, &mut s, &mut x, p, "Test Goblin Maker", None);
    let bear = resolve(&t, &mut s, &mut x, p, "Test Green Bear", None);
    assert_eq!(counters(&s, bear), 1);
}

/// A permanent that is on the battlefield without having chosen, as a copy put there without
/// entering would be, has no chosen value: its ability reads nothing and gives no counter.
#[test]
fn a_permanent_that_chose_nothing_matches_nothing() {
    let (t, mut s, p, mut x) = game();
    let mimic = to_hand(&t, &mut s, p, "Test Mimic");
    s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        mimic,
        Zone::Battlefield,
        Place::Top,
    )
    .unwrap();
    assert_eq!(s.zone(ZoneKey::Of(p, Zone::Battlefield)).count(), 1);
    assert_eq!(s.chosen(mimic), None);
    let red = resolve(&t, &mut s, &mut x, p, "Test Red Goblin", None);
    let shifter = resolve(&t, &mut s, &mut x, p, "Test Changeling", None);
    assert_eq!([counters(&s, red), counters(&s, shifter)], [0, 0]);
}

/// A trigger's subject reads the type its permanent chose, both of a creature that enters and of
/// one that dies: with Goblin chosen, a Goblin is counted each time and a Bear never is.
#[test]
fn a_trigger_is_about_the_creatures_of_the_chosen_type() {
    let (t, mut s, p, mut x) = game();
    let watcher = resolve(&t, &mut s, &mut x, p, "Test Watcher", Some(goblin(&t)));
    let seen = |s: &State| {
        [CounterKind::PlusOne, CounterKind::Charge].map(|kind| s.counters_of(watcher, kind))
    };
    let red = resolve(&t, &mut s, &mut x, p, "Test Red Goblin", None);
    let bear = resolve(&t, &mut s, &mut x, p, "Test Green Bear", None);
    assert_eq!(seen(&s), [1, 0]);
    for (creature, expected) in [(bear, [1, 0]), (red, [1, 2])] {
        lethal_damage(&t, &mut s, &mut x, creature);
        assert_eq!(s.object(creature).zone(), Zone::Graveyard);
        assert_eq!(seen(&s), expected);
    }
}

/// One that chose nothing has no chosen type, so its abilities trigger for no creature (see
/// CR 607.5a).
#[test]
fn a_trigger_whose_permanent_chose_nothing_is_about_nothing() {
    let (t, mut s, p, mut x) = game();
    let watcher = to_hand(&t, &mut s, p, "Test Watcher");
    s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        watcher,
        Zone::Battlefield,
        Place::Top,
    )
    .unwrap();
    assert_eq!(s.chosen(watcher), None);
    let shifter = resolve(&t, &mut s, &mut x, p, "Test Changeling", None);
    lethal_damage(&t, &mut s, &mut x, shifter);
    assert_eq!(s.object(shifter).zone(), Zone::Graveyard);
    assert_eq!(counters(&s, watcher), 0);
    assert_eq!(s.counters_of(watcher, CounterKind::Charge), 0);
}

/// Deals 1 damage to the 1/1 creature in `slot`, and passes until nothing is on the stack.
fn lethal_damage(t: &GameTable, s: &mut State, x: &mut Scratch, slot: Slot) {
    let object = s.object_ref(slot);
    let mut game = crate::facade::game::Game::new(s, t, &mut x.events);
    crate::facade::combat::damage::deal(
        &mut game,
        object,
        crate::facade::replacement::event::Recipient::Permanent(object),
        1,
        false,
    )
    .unwrap();
    loop {
        let d = decide(t, s, x, &mut Replay);
        assert_eq!(d.kind, DecisionKind::Priority);
        if s.stack().is_empty() {
            return;
        }
        apply(s, t, x, &mut Replay, index_of(&d, Opt::Pass).unwrap());
    }
}

/// A static ability's affected set reads its permanent's chosen color: with red chosen, the
/// red Goblin gets +1/+0 and the green Bear does not.
#[test]
fn a_static_ability_affects_the_permanents_of_the_chosen_color() {
    let (t, mut s, p, mut x) = game();
    let red = ChosenValue::Color(Colors::RED);
    resolve(&t, &mut s, &mut x, p, "Test Banner", Some(red));
    let goblin = resolve(&t, &mut s, &mut x, p, "Test Red Goblin", None);
    let bear = resolve(&t, &mut s, &mut x, p, "Test Green Bear", None);
    assert_eq!((s.power(&t, goblin), s.toughness(&t, goblin)), (2, 1));
    assert_eq!((s.power(&t, bear), s.toughness(&t, bear)), (1, 1));
}

/// `Filter::Whose(&Players::Chosen)` works in a static ability's affected set without
/// panicking, and a target spec with `Filter::Chosen` reads the source's chosen value.
#[test]
fn chosen_player_filter_and_chosen_type_target_spec() {
    use crate::facade::replacement::event::Sink;
    use vellum_card::prelude::{Cost, TargetKind, TargetSpec, card, creature, destroy, target};
    use vellum_rules::continuous::layers;

    static CHOSEN_LORD: CardDef = card(
        "Test Chosen Player Lord",
        &[Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ENCHANTMENT)
            .abilities(&[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::All {
                        zone: CardZone::Battlefield,
                        filter: Filter::All(&[creature(), Filter::Whose(&Players::Chosen)]),
                    },
                    condition: None,
                    modifications: &[Modification::ModifyPt(1, 1)],
                }),
            ])],
    );
    static CHOSEN_KILLER: CardDef = card(
        "Test Chosen Type Killer",
        &[Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ARTIFACT)
            .abilities(&[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
                Ability::activated(Cost::NONE)
                    .target(&TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[creature(), Filter::Chosen(ChosenKind::CreatureType)]),
                    ))
                    .effect(&destroy(target())),
            ])],
    );
    static CARDS: CardTable =
        CardTable::new(&[&CHOSEN_LORD, &CHOSEN_KILLER, &GOBLIN, &BEAR, &LAND]);
    const DECK: &[(u8, &str)] = &[
        (4, "Test Chosen Player Lord"),
        (4, "Test Chosen Type Killer"),
        (4, "Test Red Goblin"),
        (4, "Test Green Bear"),
        (24, "Test Filler Land"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let p = s.turn().starting_player();
    let opp = s.opponents_of(p).in_seat_order().next().unwrap();
    let mut x = Scratch::new();

    let (mine, theirs) = (
        to_hand(&t, &mut s, p, "Test Red Goblin"),
        to_hand(&t, &mut s, opp, "Test Green Bear"),
    );
    s.move_object(&mut Sink::off(), mine, Zone::Battlefield, Place::Top)
        .unwrap();
    s.move_object(&mut Sink::off(), theirs, Zone::Battlefield, Place::Top)
        .unwrap();
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    resolve(&t, &mut s, &mut x, p, "Test Chosen Player Lord", None);
    assert_eq!((s.power(&t, mine), s.toughness(&t, mine)), (1, 1));
    assert_eq!((s.power(&t, theirs), s.toughness(&t, theirs)), (2, 2));

    let killer = resolve(
        &t,
        &mut s,
        &mut x,
        p,
        "Test Chosen Type Killer",
        Some(goblin(&t)),
    );
    let d = decide(&t, &mut s, &mut x, &mut Replay);
    let act = (0..d.len() as u16)
        .map(crate::facade::Choice)
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. }) if slot == killer))
        .expect("killer ability is offered");
    apply(&mut s, &t, &mut x, &mut Replay, act);
    for _ in 0..2 {
        let d = decide(&t, &mut s, &mut x, &mut Replay);
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            index_of(&d, Opt::Pass).expect("pass"),
        );
    }
    assert_eq!(s.object(mine).zone(), Zone::Graveyard);
    assert_eq!(s.object(theirs).zone(), Zone::Battlefield);
}

/// With Goblin chosen as the permanent entered, its ability that looks at the top three
/// cards offers the Goblin among them, and neither the Bear nor the land (see [CR 607.2d]).
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
#[test]
fn a_dig_takes_a_card_of_the_chosen_type() {
    use crate::facade::replacement::event::Sink;
    use vellum_card::prelude::{Cost, card};
    use vellum_rules::continuous::layers;

    static TAKE: Choose = may_reveal_into_hand(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Chosen(ChosenKind::CreatureType),
    ]));
    static DIGGER: CardDef = card(
        "Test Chosen Type Digger",
        &[Face::EMPTY
            .cost(vellum_card::ManaCost::NONE)
            .types(Types::ARTIFACT)
            .abilities(&[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
                Ability::activated(Cost::NONE).effect(&dig(
                    Players::You,
                    3,
                    Taken::Choose(&TAKE),
                    LibraryOrder::Random,
                )),
            ])],
    );
    static CARDS: CardTable = CardTable::new(&[&DIGGER, &GOBLIN, &BEAR, &LAND]);
    const DECK: &[(u8, &str)] = &[
        (4, "Test Chosen Type Digger"),
        (4, "Test Red Goblin"),
        (4, "Test Green Bear"),
        (28, "Test Filler Land"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let p = s.turn().starting_player();
    let mut x = Scratch::new();
    let digger = resolve(
        &t,
        &mut s,
        &mut x,
        p,
        "Test Chosen Type Digger",
        Some(goblin(&t)),
    );
    let top = ["Test Filler Land", "Test Green Bear", "Test Red Goblin"].map(|name| {
        let slot = to_hand(&t, &mut s, p, name);
        s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Top)
            .unwrap();
        slot
    });
    let [_, bear, goblin_card] = top;
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();

    let d = decide(&t, &mut s, &mut x, &mut Replay);
    let act = (0..d.len() as u16)
        .map(crate::facade::Choice)
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. }) if slot == digger))
        .expect("the dig is offered");
    apply(&mut s, &t, &mut x, &mut Replay, act);
    let mut offered = false;
    loop {
        let d = decide(&t, &mut s, &mut x, &mut Replay);
        if d.kind == DecisionKind::Priority {
            if s.stack().is_empty() {
                break;
            }
            let pass = index_of(&d, Opt::Pass).expect("pass");
            apply(&mut s, &t, &mut x, &mut Replay, pass);
            continue;
        }
        // "Whether to take a card" is about the cards it could be.
        let choice = if let Some(yes) = index_of(&d, Opt::Yes) {
            assert!(d.about.contains(goblin_card), "{d:?}");
            assert!(!d.about.contains(bear), "{d:?}");
            offered = true;
            yes
        } else {
            index_of(&d, Opt::Object(goblin_card)).expect("the Goblin is offered")
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    assert!(offered, "the dig asked for no card");
    assert_eq!(s.object(goblin_card).zone(), Zone::Hand);
    assert_eq!(s.object(bear).zone(), Zone::Library);
}
