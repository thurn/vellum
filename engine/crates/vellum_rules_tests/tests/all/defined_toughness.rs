//! A characteristic-defining ability that defines a creature's toughness alone ([CR 604.3]),
//! such as People of the Woods's and Daxos, Blessed by the Sun's "toughness is equal to
//! [amount]". It applies in layer 7a ([CR 613.4a]): "Effects from characteristic-defining
//! abilities that define power and/or toughness are applied." The power keeps its printed
//! number, counters still apply in layer 7c, an effect that sets base power and toughness in
//! layer 7b overrides it, a copy copies it ([CR 707.2]), and off the battlefield it defines
//! the toughness a card shows.
//!
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
//! [CR 613.4a]: https://yawgatog.com/resources/magic-rules/#R6134a
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072

use vellum_card::mana::mana;
use vellum_card::phrases::{pt_are, toughness_is};
use vellum_card::{Amount, Colors, Objects, Players, Subtype, Subtypes};

use crate::facade::card::{Ability, CardDef, Face, LayerSpec, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Continuous, CounterKind, Duration, LayerChange, TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{CardTable, GameTable, Profile, State, continuous::layers};
use vellum_kernel::format::Format;

use super::events::find;

/// "The number of Forests you control".
static FORESTS: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
    ]),
});

/// People of the Woods: "This creature's toughness is equal to the number of Forests you
/// control." A 1/*.
static WOODS: CardDef = CardDef {
    name: "Test Woods",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(0),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[toughness_is(&FORESTS)],
        })],
        ..Face::EMPTY.cost(mana("{G}{G}"))
    }],
    tokens: &[],
};

/// Daxos, Blessed by the Sun's first ability: "This creature's toughness is equal to your
/// devotion to white." A 2/* that costs {W}{W}.
static DEVOTED: CardDef = CardDef {
    name: "Test Devoted",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(0),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[toughness_is(&Amount::Devotion {
                players: Players::You,
                colors: Colors::WHITE,
            })],
        })],
        ..Face::EMPTY.cost(mana("{W}{W}"))
    }],
    tokens: &[],
};

/// A land with the subtype Forest.
static FOREST: CardDef = CardDef {
    name: "Test Forest",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        subtypes: vellum_card::SubtypeWords::new(Subtypes::of(&[Subtype::Forest])),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A white enchantment with two white mana symbols, for devotion to white.
static SHRINE: CardDef = CardDef {
    name: "Test Shrine",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face::EMPTY.cost(mana("{W}{W}")).types(Types::ENCHANTMENT)],
    tokens: &[],
};

/// A 2/2 creature with no abilities, to become a copy.
static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY.cost(mana("{1}{G}"))
    }],
    tokens: &[],
};

/// "The number of other creature cards in your graveyard".
static OTHERS: Amount = Amount::Count(&Objects::Other(&Objects::InZoneOf {
    zone: Zone::Graveyard,
    players: &Players::You,
    filter: Filter::Types(Types::CREATURE),
}));

/// "This creature's power and toughness are each equal to the number of other creature cards in
/// your graveyard."
static BURIED: CardDef = CardDef {
    name: "Test Buried",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(0),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&OTHERS, &OTHERS)],
        })],
        ..Face::EMPTY.cost(mana("{2}{B}"))
    }],
    tokens: &[],
};

/// "The number of experience counters you have".
static EXPERIENCE: Amount = Amount::PlayerCounters(Players::You, CounterKind::Experience);

/// "This creature's power and toughness are each equal to the number of experience counters you
/// have.", the ability of the Spirits that Daxos the Returned creates.
static EXPERIENCED: CardDef = CardDef {
    name: "Test Experienced",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(0),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&EXPERIENCE, &EXPERIENCE)],
        })],
        ..Face::EMPTY.cost(mana("{W}{B}"))
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &WOODS,
    &DEVOTED,
    &FOREST,
    &SHRINE,
    &BEAR,
    &BURIED,
    &EXPERIENCED,
]);

fn game() -> (GameTable, State) {
    let deck: &[(u8, &str)] = &[
        (2, "Test Woods"),
        (2, "Test Devoted"),
        (6, "Test Forest"),
        (4, "Test Shrine"),
        (2, "Test Bear"),
        (2, "Test Buried"),
        (3, "Test Experienced"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    (t, s)
}

fn refresh(t: &GameTable, s: &mut State) {
    layers::refresh(s, t, &mut Sink::off()).unwrap();
}

/// Moves one of `player`'s cards called `name` to `zone` and refreshes the layers.
fn put(t: &GameTable, s: &mut State, player: Seat, name: &str, zone: Zone) -> Slot {
    let slot = find(s, t, player, name);
    s.move_object(&mut Sink::off(), slot, zone, Place::Top)
        .unwrap();
    refresh(t, s);
    slot
}

fn pt(s: &State, slot: Slot) -> (i8, i8) {
    let d = s.derived(slot);
    (d.power, d.toughness)
}

/// Runs the state-based actions once.
fn state_based_actions(t: &GameTable, s: &mut State) {
    crate::facade::sba::check(s, t, &mut Sink::off()).unwrap();
}

/// With no Forest its toughness is 0, and state-based actions put it into its owner's
/// graveyard ([CR 704.5f]): "If a creature has toughness 0 or less, it's put into its
/// owner's graveyard."
///
/// [CR 704.5f]: https://yawgatog.com/resources/magic-rules/#R7045f
#[test]
fn with_no_forests_it_has_toughness_zero_and_dies() {
    let (t, mut s) = game();
    let woods = put(&t, &mut s, Seat::P0, "Test Woods", Zone::Battlefield);
    assert_eq!(pt(&s, woods), (1, 0));
    state_based_actions(&t, &mut s);
    assert_eq!(s.object(woods).zone(), Zone::Graveyard);
}

/// It counts only the Forests its controller controls, and the count follows them: the
/// power keeps its printed 1.
#[test]
fn its_toughness_counts_the_forests_its_controller_controls() {
    let (t, mut s) = game();
    let woods = put(&t, &mut s, Seat::P0, "Test Woods", Zone::Battlefield);
    put(&t, &mut s, Seat::P0, "Test Forest", Zone::Battlefield);
    put(&t, &mut s, Seat::P0, "Test Forest", Zone::Battlefield);
    put(&t, &mut s, Seat::P1, "Test Forest", Zone::Battlefield);
    assert_eq!(pt(&s, woods), (1, 2));
}

/// A +1/+1 counter applies in layer 7c, after the definition of layer 7a.
#[test]
fn a_counter_applies_after_the_definition() {
    let (t, mut s) = game();
    let woods = put(&t, &mut s, Seat::P0, "Test Woods", Zone::Battlefield);
    put(&t, &mut s, Seat::P0, "Test Forest", Zone::Battlefield);
    let on = s.current(s.object_ref(woods)).unwrap();
    s.add_counters(on, CounterKind::PlusOne, 1, true).unwrap();
    refresh(&t, &mut s);
    assert_eq!(pt(&s, woods), (2, 2));
}

/// An effect that sets base power and toughness to 1/1 applies in layer 7b
/// ([CR 613.4b]): "Effects that set power and/or toughness to a specific number or value are
/// applied." It comes after layer 7a, so it overrides the defined toughness.
///
/// [CR 613.4b]: https://yawgatog.com/resources/magic-rules/#R6134b
#[test]
fn a_base_power_and_toughness_overrides_the_definition() {
    let (t, mut s) = game();
    let woods = put(&t, &mut s, Seat::P0, "Test Woods", Zone::Battlefield);
    for _ in 0..3 {
        put(&t, &mut s, Seat::P0, "Test Forest", Zone::Battlefield);
    }
    assert_eq!(pt(&s, woods), (1, 3));
    let (card, _) = s.copiable(woods).record(&t);
    let on = s.permanent_at(woods).unwrap();
    s.start_effect(
        card,
        Continuous::Layer(on, LayerChange::SetBasePt(1, 1)),
        Duration::Indefinite,
    )
    .unwrap();
    refresh(&t, &mut s);
    assert_eq!(pt(&s, woods), (1, 1));
}

/// A creature that becomes a copy of it acquires its characteristic-defining ability with
/// its other copiable values ([CR 707.2]): "When copying an object, the copy acquires the
/// copiable values of the original object's characteristics". The 2/2 becomes a 1/* that
/// counts its own controller's Forests.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[test]
fn a_copy_copies_the_definition() {
    let (t, mut s) = game();
    let woods = put(&t, &mut s, Seat::P0, "Test Woods", Zone::Battlefield);
    let bear = put(&t, &mut s, Seat::P1, "Test Bear", Zone::Battlefield);
    put(&t, &mut s, Seat::P0, "Test Forest", Zone::Battlefield);
    for _ in 0..2 {
        put(&t, &mut s, Seat::P1, "Test Forest", Zone::Battlefield);
    }
    assert_eq!(pt(&s, bear), (2, 2));
    let (card, _) = s.copiable(bear).record(&t);
    let permanent = s.permanent_at(bear).unwrap();
    let values = s.copiable(woods);
    s.become_copy(
        &t,
        card,
        permanent,
        values,
        crate::facade::state::Duration::Indefinite,
    )
    .unwrap();
    refresh(&t, &mut s);
    assert_eq!(pt(&s, woods), (1, 1));
    assert_eq!(pt(&s, bear), (1, 2));
}

/// Its size follows the counters of the player who controls it, and in a hand or a graveyard those of
/// its owner. With no counter it is 0/0 and dies.
#[test]
fn its_size_follows_the_counters_its_controller_has() {
    let (t, mut s) = game();
    s.add_player_counters(Seat::P0, CounterKind::Experience, 2)
        .unwrap();
    s.add_player_counters(Seat::P1, CounterKind::Experience, 5)
        .unwrap();
    let spirit = put(&t, &mut s, Seat::P0, "Test Experienced", Zone::Battlefield);
    assert_eq!(pt(&s, spirit), (2, 2));
    s.add_player_counters(Seat::P0, CounterKind::Experience, 1)
        .unwrap();
    s.add_player_counters(Seat::P0, CounterKind::Energy, 4)
        .unwrap();
    refresh(&t, &mut s);
    assert_eq!(pt(&s, spirit), (3, 3));
    let on = s.permanent(s.object_ref(spirit)).unwrap();
    let mut events = crate::facade::Scratch::new();
    super::events::with_game(&t, &mut s, &mut events, spirit, |game, resolution| {
        let stolen = Continuous::Layer(on, LayerChange::Control(Seat::P1));
        crate::facade::continuous::start(game, resolution, stolen, Duration::EndOfTurn).unwrap();
    });
    refresh(&t, &mut s);
    assert_eq!(pt(&s, spirit), (5, 5));
    for zone in [Zone::Graveyard, Zone::Hand] {
        let other = put(&t, &mut s, Seat::P0, "Test Experienced", zone);
        assert_eq!((s.power(&t, other), s.toughness(&t, other)), (3, 3));
    }

    let (t, mut s) = game();
    let spirit = put(&t, &mut s, Seat::P0, "Test Experienced", Zone::Battlefield);
    assert_eq!(pt(&s, spirit), (0, 0));
    state_based_actions(&t, &mut s);
    assert_eq!(s.object(spirit).zone(), Zone::Graveyard);
}

/// Off the battlefield the ability still works ([CR 604.3]): "Characteristic-defining
/// abilities function in all zones." A card in a hand has its owner's devotion to white as
/// its toughness, the number the view shows of it.
///
/// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
#[test]
fn in_a_hand_its_toughness_is_its_owners_devotion() {
    let (t, mut s) = game();
    let devoted = put(&t, &mut s, Seat::P0, "Test Devoted", Zone::Hand);
    assert_eq!((s.power(&t, devoted), s.toughness(&t, devoted)), (2, 0));
    put(&t, &mut s, Seat::P0, "Test Shrine", Zone::Battlefield);
    put(&t, &mut s, Seat::P0, "Test Shrine", Zone::Battlefield);
    put(&t, &mut s, Seat::P1, "Test Shrine", Zone::Battlefield);
    assert_eq!((s.power(&t, devoted), s.toughness(&t, devoted)), (2, 4));
}

/// With 2 damage marked, it survives while its devotion is 4 (its own two symbols and a
/// Shrine's), and dies once the Shrine leaves and its toughness falls to its own 2: lethal
/// damage ([CR 704.5g]): "If a creature has toughness greater than 0, it has damage marked
/// on it, and the total damage marked on it is greater than or equal to its toughness, that
/// creature has been dealt lethal damage and is destroyed."
///
/// [CR 704.5g]: https://yawgatog.com/resources/magic-rules/#R7045g
#[test]
fn damage_marked_kills_it_once_its_devotion_falls() {
    let (t, mut s) = game();
    let devoted = put(&t, &mut s, Seat::P0, "Test Devoted", Zone::Battlefield);
    let shrine = put(&t, &mut s, Seat::P0, "Test Shrine", Zone::Battlefield);
    assert_eq!(pt(&s, devoted), (2, 4));
    s.board().set_damage(devoted, 2);
    state_based_actions(&t, &mut s);
    assert_eq!(s.object(devoted).zone(), Zone::Battlefield);
    s.move_object(&mut Sink::off(), shrine, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&t, &mut s);
    assert_eq!(pt(&s, devoted), (2, 2));
    state_based_actions(&t, &mut s);
    assert_eq!(s.object(devoted).zone(), Zone::Graveyard);
}

/// "Other creature cards in your graveyard" leaves out the card itself, which is one of them while
/// it is in the graveyard ([CR 604.3]: "Characteristic-defining abilities function in all zones."),
/// and counts another copy of it. A permanent, a card in a hand and a spell count them all.
///
/// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
#[test]
fn in_the_graveyard_it_does_not_count_itself() {
    let (t, mut s) = game();
    let here = put(&t, &mut s, Seat::P0, "Test Buried", Zone::Battlefield);
    assert_eq!(pt(&s, here), (0, 0));
    put(&t, &mut s, Seat::P0, "Test Bear", Zone::Graveyard);
    put(&t, &mut s, Seat::P0, "Test Forest", Zone::Graveyard);
    put(&t, &mut s, Seat::P1, "Test Bear", Zone::Graveyard);
    assert_eq!(pt(&s, here), (1, 1));
    let buried = put(&t, &mut s, Seat::P0, "Test Buried", Zone::Graveyard);
    assert_eq!(
        pt(&s, here),
        (2, 2),
        "the card in the graveyard is another one"
    );
    assert_eq!(s.power(&t, buried), 1);
    s.move_object(&mut Sink::off(), here, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&t, &mut s);
    assert_eq!(s.power(&t, buried), 2);
    s.move_object(&mut Sink::off(), here, Zone::Hand, Place::Top)
        .unwrap();
    refresh(&t, &mut s);
    assert_eq!(s.power(&t, here), 2, "in a hand it counts every such card");
    let spell = s.spell_power_toughness(&t, Seat::P0, buried, vellum_card::FaceIx::FRONT);
    assert_eq!(
        spell,
        (1, 1),
        "a spell cast from the graveyard is no longer in it"
    );
}
