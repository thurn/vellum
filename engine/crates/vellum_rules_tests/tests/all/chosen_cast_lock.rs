//! Chosen-color and shared-name casting prohibitions and opponent empty-hand static conditions.

use vellum_card::{
    Amount, ChosenKind, Colors, Comparison, Condition, Filter, Governed, Keywords, LayerSpec,
    Modification, Named, Objects, Players, RuleChange, When,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::format::Format;
use vellum_rules::continuous::layers;

use crate::facade::card::{Ability, CardDef, Face, Replacement, Types};
use crate::facade::replacement::event::Sink;
use crate::facade::scratch::Scratch;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Decision, DecisionKind, GameTable, Opt, Profile, Replay, Seat, Slot, State, Step,
    apply, next,
};

use super::begin;
use super::cast::{Game, cast, index_of};

fn decide(t: &GameTable, s: &mut State, x: &mut Scratch) -> Decision {
    let Step::Decide(d) = next(s, t, x, &mut Replay) else {
        panic!("expected decision");
    };
    d
}

fn to_hand(t: &GameTable, s: &mut State, player: Seat, name: &str) -> Slot {
    let slot = crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library)))
        .find(|&slot| s.definition_name(t, slot) == name)
        .expect("card in library");
    s.move_object(&mut Sink::off(), slot, Zone::Hand, Place::Top)
        .unwrap();
    slot
}

fn put_on_battlefield(t: &GameTable, s: &mut State, player: Seat, name: &str) -> Slot {
    let slot = to_hand(t, s, player, name);
    s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    layers::refresh(s, t, &mut Sink::off()).unwrap();
    slot
}

static COLOR_LOCK: CardDef = CardDef {
    name: "Test Color Lock",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
            Ability::rule_change(&RuleChange {
                players: Players::EachOpponent,
                what: Governed::CastSpells(Filter::Chosen(ChosenKind::Color)),
                when: When::Never,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static RED_INST: CardDef = CardDef {
    name: "Test Red Instant",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        colors: Colors::RED,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static RW_INST: CardDef = CardDef {
    name: "Test RW Instant",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        colors: Colors::RED.union(Colors::WHITE),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BLUE_INST: CardDef = CardDef {
    name: "Test Blue Instant",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        colors: Colors::BLUE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "As this creature enters, choose artifact or instant. Players can't cast spells of the chosen
/// type."
static TYPE_LOCK: CardDef = CardDef {
    name: "Test Type Lock",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::replacing(&Replacement::choose_card_type_as_enters_among(
                &Filter::Types(Types::ARTIFACT.union(Types::INSTANT)),
            )),
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::CastSpells(Filter::Chosen(ChosenKind::CardType)),
                when: When::Never,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// An artifact creature with flash, which its owner may cast when they may cast an instant.
static FLASH_GOLEM: CardDef = CardDef {
    name: "Test Flash Golem",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(1),
        toughness: Some(1),
        keywords: Keywords::FLASH,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static LOCK_CARDS: CardTable = CardTable::new(&[
    &COLOR_LOCK,
    &RED_INST,
    &RW_INST,
    &BLUE_INST,
    &TYPE_LOCK,
    &FLASH_GOLEM,
]);

/// "Players can't cast spells of the chosen type" stops every player, the controller among them. A
/// spell with another card type beside the chosen one is of that type too. Two permanents that make
/// the same rule change each stop the type they chose, and one that chose none stops nothing.
#[test]
fn chosen_card_type_cast_lock_blocks_every_player() {
    const DECK: &[(u8, &str)] = &[
        (10, "Test Type Lock"),
        (10, "Test Red Instant"),
        (10, "Test Flash Golem"),
    ];
    let artifact = ChosenValue::CardType(card_type_number(Types::ARTIFACT));
    let instant = ChosenValue::CardType(card_type_number(Types::INSTANT));
    for (chosen, instants, golems) in [
        (&[][..], true, true),
        (&[artifact][..], true, false),
        (&[instant][..], false, true),
        (&[artifact, instant][..], false, false),
    ] {
        let mut g = Game::with(&LOCK_CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        // One of the permanents belongs to each player.
        for (&value, owner) in chosen.iter().zip([me, them]) {
            let lock = g.give(owner, "Test Type Lock", Zone::Battlefield);
            g.s.link_chosen(lock, value).unwrap();
        }
        for player in [me, them] {
            g.main(player);
            let instant = g.give(player, "Test Red Instant", Zone::Hand);
            let golem = g.give(player, "Test Flash Golem", Zone::Hand);
            let d = g.decide();
            assert_eq!(d.player, player);
            assert_eq!(index_of(&d, cast(instant)).is_some(), instants);
            assert_eq!(index_of(&d, cast(golem)).is_some(), golems);
        }
    }
}

/// The number by which a permanent keeps its choice of the card type `types`.
fn card_type_number(types: Types) -> u8 {
    let at = (vellum_kernel::chosen::CARD_TYPES.iter()).position(|&(each, _)| each == types);
    u8::try_from(at.expect("a card type")).unwrap()
}

/// "Your opponents can't cast spells of the chosen color": opponents cannot cast mono-colored
/// or multicolored spells of that color, can cast other colors, and the controller can still
/// cast spells of the chosen color.
#[test]
fn chosen_color_cast_lock_blocks_opponents_only() {
    const DECK: &[(u8, &str)] = &[
        (10, "Test Color Lock"),
        (10, "Test Red Instant"),
        (10, "Test RW Instant"),
        (10, "Test Blue Instant"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &LOCK_CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let mut x = Scratch::new();
    while s.turn().step() != TurnStep::PrecombatMain {
        let d = decide(&t, &mut s, &mut x);
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            index_of(&d, Opt::Pass).unwrap(),
        );
    }
    let p = s.turn().active();
    let opp = s.opponents_of(p).in_seat_order().next().unwrap();

    // Cast the lock creature and choose red as it enters.
    let lock = to_hand(&t, &mut s, p, "Test Color Lock");
    let d = decide(&t, &mut s, &mut x);
    let cast_ix = index_of(&d, cast(lock)).expect("cast lock");
    apply(&mut s, &t, &mut x, &mut Replay, cast_ix);
    let d = loop {
        let d = decide(&t, &mut s, &mut x);
        if d.kind != DecisionKind::Priority || s.stack().is_empty() {
            break d;
        }
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            index_of(&d, Opt::Pass).unwrap(),
        );
    };
    let red = index_of(
        &d,
        Opt::numbered(ChosenValue::<vellum_kernel::Small>::Color(Colors::RED).number()),
    )
    .expect("choose red");
    apply(&mut s, &t, &mut x, &mut Replay, red);

    let opp_red = to_hand(&t, &mut s, opp, "Test Red Instant");
    let opp_rw = to_hand(&t, &mut s, opp, "Test RW Instant");
    let opp_blue = to_hand(&t, &mut s, opp, "Test Blue Instant");
    let my_red = to_hand(&t, &mut s, p, "Test Red Instant");
    let d = decide(&t, &mut s, &mut x);
    assert!(index_of(&d, cast(my_red)).is_some());
    apply(
        &mut s,
        &t,
        &mut x,
        &mut Replay,
        index_of(&d, Opt::Pass).unwrap(),
    );
    let d = decide(&t, &mut s, &mut x);
    assert_eq!(d.player, opp);
    assert!(index_of(&d, cast(opp_red)).is_none());
    assert!(index_of(&d, cast(opp_rw)).is_none());
    assert!(index_of(&d, cast(opp_blue)).is_some());
}

/// "Gets +3/+3 as long as an opponent has no cards in hand" recomputes via `Inputs::HAND`.
#[test]
fn fewest_opposing_hand_updates_with_hand_changes() {
    static SPECTER: CardDef = CardDef {
        name: "Test Empty Hand Buff",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            power: Some(2),
            toughness: Some(2),
            abilities: &[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    Amount::Fewest(
                        Players::EachOpponent,
                        &Amount::Count(&Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: &Players::You,
                            filter: Filter::Any,
                        }),
                    ),
                    Comparison::Equal,
                    Amount::Fixed(0),
                )),
                modifications: &[Modification::ModifyPt(3, 3)],
            })],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static CARDS: CardTable = CardTable::new(&[&SPECTER]);
    const DECK: &[(u8, &str)] = &[(40, "Test Empty Hand Buff")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let p = s.turn().starting_player();
    let opp = s.opponents_of(p).in_seat_order().next().unwrap();

    let specter = put_on_battlefield(&t, &mut s, p, "Test Empty Hand Buff");
    let card = to_hand(&t, &mut s, opp, "Test Empty Hand Buff");
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    assert_eq!((s.power(&t, specter), s.toughness(&t, specter)), (2, 2));

    while let Some(c) = crate::fixture_slots(s.zone(ZoneKey::Of(opp, Zone::Hand))).next() {
        s.move_object(&mut Sink::off(), c, Zone::Graveyard, Place::Top)
            .unwrap();
    }
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    assert_eq!((s.power(&t, specter), s.toughness(&t, specter)), (5, 5));

    s.move_object(&mut Sink::off(), card, Zone::Hand, Place::Top)
        .unwrap();
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    assert_eq!((s.power(&t, specter), s.toughness(&t, specter)), (2, 2));
}

/// "Your opponents can't cast spells with the same name as a permanent you control.": the filter
/// is read for the controller of the permanent that says it, so a permanent of the opponent's own
/// stops nothing, and the lock's controller may cast any name.
#[test]
fn names_of_permanents_are_read_for_the_locks_controller() {
    static NAME_LOCK: CardDef = CardDef {
        name: "Test Name Lock",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[Ability::rule_change(&RuleChange {
                players: Players::EachOpponent,
                what: Governed::CastNamed(Named::OfPermanent(&Filter::Whose(&Players::You))),
                when: When::Never,
            })],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    const BODY: Face = Face {
        types: Types::CREATURE.union(Types::ARTIFACT),
        power: Some(1),
        toughness: Some(1),
        keywords: Keywords::FLASH,
        has_mana_cost: true,
        ..Face::EMPTY
    };
    const fn creature(name: &'static str) -> CardDef {
        CardDef {
            name,
            shape: vellum_card::definition::Shape::Single,
            faces: &[BODY],
            tokens: &[],
        }
    }
    static MINE: CardDef = creature("Test Mine");
    static THEIRS: CardDef = creature("Test Theirs");
    static CARDS: CardTable = CardTable::new(&[&NAME_LOCK, &MINE, &THEIRS]);
    const DECK: &[(u8, &str)] = &[
        (10, "Test Name Lock"),
        (15, "Test Mine"),
        (15, "Test Theirs"),
    ];
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Name Lock", Zone::Battlefield);
    g.give(me, "Test Mine", Zone::Battlefield);
    g.give(them, "Test Theirs", Zone::Battlefield);
    let [my_mine, my_theirs] =
        ["Test Mine", "Test Theirs"].map(|name| g.give(me, name, Zone::Hand));
    let [their_mine, their_theirs] =
        ["Test Mine", "Test Theirs"].map(|name| g.give(them, name, Zone::Hand));
    g.main(me);
    assert!(g.offers_cast(my_mine) && g.offers_cast(my_theirs));
    g.pick(Opt::Pass);
    assert!(
        !g.offers_cast(their_mine),
        "a permanent the lock's controller controls has the name"
    );
    assert!(
        g.offers_cast(their_theirs),
        "only the opponent's own permanent has the name"
    );
}
