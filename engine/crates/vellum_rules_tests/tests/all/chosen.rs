//! A value a permanent chooses as it enters: a color, a creature type or a card name
//! ([CR 614.12a]): "If a replacement effect that modifies how a permanent enters the
//! battlefield requires a choice, that choice is made before the permanent enters the
//! battlefield." The permanent remembers it while it stays.
//!
//! [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a

use vellum_card::{ChosenKind, Colors, Subtype, Subtypes};
use vellum_kernel::chosen::{ANOTHER, ChosenValue};

use crate::facade::card::{Ability, CardDef, Face, Purpose, Replacement, Types};
use crate::facade::scratch::Scratch;
use crate::facade::state::{Pending, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    Answers, CardTable, Choice, Decision, DecisionKind, GameTable, Opt, Profile, Replay, Seat,
    Slot, State, Step, apply, next,
};
use vellum_kernel::format::Format;

use super::begin;
use super::cast::{cast, index_of};

/// "As this artifact enters, choose a color."
pub(super) static PAINTER: CardDef = CardDef {
    name: "Test Painter",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::replacing(&Replacement::choose_as_enters(
            ChosenKind::Color,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "As this artifact enters, choose a card name."
pub(super) static NEEDLE: CardDef = CardDef {
    name: "Test Needle",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::replacing(&Replacement::choose_as_enters(
            ChosenKind::CardName,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "As this land enters, choose a creature type."
pub(super) static CAVERN: CardDef = CardDef {
    name: "Test Cavern",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[Ability::replacing(&Replacement::choose_as_enters(
            ChosenKind::CreatureType,
        ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A creature whose type the game numbers, and the token it makes, whose name no card has.
pub(super) static GOBLIN: CardDef = CardDef {
    name: "Test Goblin",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        subtypes: crate::facade::card::SubtypeWords::new(Subtypes::of(&[Subtype::Goblin])),
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[&GOBLIN_TOKEN],
};

static GOBLIN_TOKEN: CardDef = CardDef {
    name: "Test Goblin Token",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        subtypes: crate::facade::card::SubtypeWords::new(Subtypes::of(&[Subtype::Goblin])),
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

pub(super) static LAND: CardDef = CardDef {
    name: "Test Plain Land",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        ..Face::EMPTY
    }],
    tokens: &[],
};

pub(super) static CARDS: CardTable = CardTable::new(&[&PAINTER, &NEEDLE, &CAVERN, &GOBLIN, &LAND]);

pub(super) const DECK: &[(u8, &str)] = &[
    (4, "Test Painter"),
    (4, "Test Needle"),
    (4, "Test Cavern"),
    (4, "Test Goblin"),
    (24, "Test Plain Land"),
];

/// A game in the starting player's first main phase, with that player.
fn game() -> (GameTable, State, Seat) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let p = s.turn().starting_player();
    (t, s, p)
}

/// Moves a copy of `name` from `player`'s library to their hand.
pub(super) fn to_hand(t: &GameTable, s: &mut State, player: Seat, name: &str) -> Slot {
    let slot = (crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library))))
        .find(|&slot| s.definition_name(t, slot) == name)
        .unwrap();
    s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        slot,
        Zone::Hand,
        Place::Top,
    )
    .unwrap();
    slot
}

pub(super) fn decide(
    t: &GameTable,
    s: &mut State,
    x: &mut Scratch,
    a: &mut dyn Answers,
) -> Decision {
    match next(s, t, x, a) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

/// Casts `slot`, a spell with no cost, and passes until a decision other than priority comes
/// or the stack is empty.
fn cast_and_pass(t: &GameTable, s: &mut State, x: &mut Scratch, slot: Slot) -> Decision {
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
        if d.kind != DecisionKind::Priority || s.stack().is_empty() {
            return d;
        }
        apply(s, t, x, &mut Replay, index_of(&d, Opt::Pass).unwrap());
    }
}

/// The choice of `d` that names `value`.
fn choice_of(d: &Decision, value: ChosenValue) -> Choice {
    index_of(d, Opt::numbered(value.number())).expect("a candidate for the value")
}

/// A permanent spell asks its controller for a color as it resolves, among the five, and the
/// permanent enters remembering the one chosen.
#[test]
fn a_permanent_spell_chooses_a_color_as_it_enters() {
    let (t, mut s, p) = game();
    let mut x = Scratch::new();
    let painter = to_hand(&t, &mut s, p, "Test Painter");
    let d = cast_and_pass(&t, &mut s, &mut x, painter);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Color, p));
    assert!(matches!(s.pending(), Pending::Resolving(_)));
    let offered: Vec<_> = (0..d.len() as u16)
        .map(|i| d.candidates.option(Choice(i)))
        .collect();
    let numbers: Vec<_> = (0..5).map(|n| Some(Opt::Number(n))).collect();
    assert_eq!(offered, numbers, "the five colors, in the rules' order");
    assert_eq!(s.object(painter).zone(), Zone::Stack, "not yet entered");
    let red = ChosenValue::Color(Colors::RED);
    apply(&mut s, &t, &mut x, &mut Replay, choice_of(&d, red));
    assert_eq!(s.object(painter).zone(), Zone::Battlefield);
    assert_eq!(s.chosen(painter), Some(red));
}

/// A land played asks for a creature type before it enters: the types the game's cards name,
/// and one for every other type.
#[test]
fn a_played_land_chooses_a_creature_type() {
    let (t, mut s, p) = game();
    let mut x = Scratch::new();
    let cavern = to_hand(&t, &mut s, p, "Test Cavern");
    let d = decide(&t, &mut s, &mut x, &mut Replay);
    let play = index_of(&d, Opt::PlayLand(cavern)).unwrap();
    apply(&mut s, &t, &mut x, &mut Replay, play);
    let d = decide(&t, &mut s, &mut x, &mut Replay);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::CreatureType, p));
    assert_eq!(s.object(cavern).zone(), Zone::Hand, "not yet entered");
    let goblin = t
        .subtypes()
        .creature_types()
        .find(|&(_, st)| st == Subtype::Goblin);
    let goblin = ChosenValue::CreatureType(Some(goblin.unwrap().0));
    let names: Vec<String> = (0..d.len() as u16)
        .map(|i| match d.candidates.option(Choice(i)) {
            Some(Opt::Number(n)) => ChosenValue::<crate::facade::layout::Small>::of_number(
                ChosenKind::CreatureType,
                n.into(),
            )
            .unwrap()
            .name(&t),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(names, ["Goblin", "Another creature type"]);
    apply(&mut s, &t, &mut x, &mut Replay, choice_of(&d, goblin));
    assert_eq!(s.object(cavern).zone(), Zone::Battlefield);
    assert_eq!(s.chosen(cavern), Some(goblin));
}

/// A name is one of the game's cards, each once, or one choice for every other name: a token's
/// name is not a card's.
#[test]
fn a_card_name_is_one_of_the_games_cards_or_another() {
    let (t, mut s, p) = game();
    let mut x = Scratch::new();
    let needle = to_hand(&t, &mut s, p, "Test Needle");
    let d = cast_and_pass(&t, &mut s, &mut x, needle);
    assert_eq!(d.prompt.purpose, Purpose::CardName);
    let names: Vec<String> = (0..d.len() as u16)
        .map(|i| match d.candidates.option(Choice(i)) {
            Some(Opt::Number(n)) => ChosenValue::<crate::facade::layout::Small>::of_number(
                ChosenKind::CardName,
                n.into(),
            )
            .unwrap()
            .name(&t),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        names,
        [
            "Test Painter",
            "Test Needle",
            "Test Cavern",
            "Test Goblin",
            "Test Plain Land",
            "Another card",
        ]
    );
    let another = ChosenValue::Name(None);
    assert_eq!(another.number(), u16::from(ANOTHER));
    apply(&mut s, &t, &mut x, &mut Replay, choice_of(&d, another));
    assert_eq!(s.chosen(needle), Some(another));
}

/// Two permanents of one card that chose different colors are told apart, and two that chose
/// the same are alike ([`State::signature`]).
#[test]
fn the_signature_tells_apart_permanents_that_chose_differently() {
    let (t, mut s, p) = game();
    let mut x = Scratch::new();
    let mut painters = Vec::new();
    for color in [Colors::RED, Colors::BLUE, Colors::RED] {
        let painter = to_hand(&t, &mut s, p, "Test Painter");
        let d = cast_and_pass(&t, &mut s, &mut x, painter);
        let value = ChosenValue::Color(color);
        apply(&mut s, &t, &mut x, &mut Replay, choice_of(&d, value));
        assert_eq!(s.chosen(painter), Some(value));
        painters.push(painter);
    }
    let [red, blue, other_red] = painters[..] else {
        unreachable!()
    };
    assert_ne!(s.signature(red), s.signature(blue));
    assert_eq!(s.signature(red), s.signature(other_red));
}

mod characteristics_mana_and_hand_counts {
    use super::*;
    use crate::facade::card::{
        Amount, Cost, Filter, LayerSpec, ManaColor, ManaCost, ManaSet, Modification, Objects,
        Players,
    };
    use crate::facade::continuous::layers;
    use crate::facade::replacement::event::Sink;
    use vellum_card::{PtSigns, Term};

    static COLOR_SETTER: CardDef = CardDef {
        name: "Test Color Setter",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::ARTIFACT,
            abilities: &[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                    },
                    condition: None,
                    modifications: &[Modification::Chosen {
                        kind: ChosenKind::Color,
                        set: true,
                    }],
                }),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static TYPE_ADDER: CardDef = CardDef {
        name: "Test Type Adder",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            subtypes: crate::facade::card::SubtypeWords::new(Subtypes::of(&[Subtype::Construct])),
            power: Some(2),
            toughness: Some(2),
            abilities: &[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[Modification::Chosen {
                        kind: ChosenKind::CreatureType,
                        set: false,
                    }],
                }),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static LAND_SETTER: CardDef = CardDef {
        name: "Test Land Setter",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::BasicLandType)),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::LAND),
                    },
                    condition: None,
                    modifications: &[Modification::Chosen {
                        kind: ChosenKind::BasicLandType,
                        set: true,
                    }],
                }),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static LAND_ADDER: CardDef = CardDef {
        name: "Test Land Adder",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::BasicLandType)),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::LAND),
                    },
                    condition: None,
                    modifications: &[Modification::Chosen {
                        kind: ChosenKind::BasicLandType,
                        set: false,
                    }],
                }),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static CHOSEN_ROCK: CardDef = CardDef {
        name: "Test Chosen Rock",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::ARTIFACT,
            abilities: &[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
                Ability::mana_of(Cost::TAP, &[Term::chosen_color()]),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static RED_CREATURE: CardDef = CardDef {
        name: "Test Red Creature",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            cost: ManaCost::new(0, [0, 0, 0, 1, 0, 0]),
            colors: Colors::RED,
            types: Types::CREATURE,
            subtypes: crate::facade::card::SubtypeWords::new(Subtypes::of(&[Subtype::Goblin])),
            power: Some(1),
            toughness: Some(1),
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static GREEN_CREATURE: CardDef = CardDef {
        name: "Test Green Creature",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            cost: ManaCost::new(0, [0, 0, 0, 0, 1, 0]),
            colors: Colors::GREEN,
            types: Types::CREATURE,
            power: Some(1),
            toughness: Some(1),
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static DUAL_LAND: CardDef = CardDef {
        name: "Test Dual Land",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::LAND,
            subtypes: crate::facade::card::SubtypeWords::new(Subtypes::of(&[
                Subtype::Island,
                Subtype::Mountain,
            ])),
            abilities: &[Ability::mana(Cost::TAP, ManaSet::one(ManaColor::Colorless))],
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static HAND_SIZED: CardDef = CardDef {
        name: "Test Hand Sized",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            power: Some(7),
            toughness: Some(7),
            abilities: &[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: None,
                    modifications: &[Modification::ModifyPtBy {
                        power: &Amount::Count(&Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: &Players::Chosen,
                            filter: Filter::Any,
                        }),
                        toughness: &Amount::Count(&Objects::InZoneOf {
                            zone: Zone::Hand,
                            players: &Players::Chosen,
                            filter: Filter::Any,
                        }),
                        signs: PtSigns::Minus,
                    }],
                }),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static EXTRA_CARDS: CardTable = CardTable::new(&[
        &COLOR_SETTER,
        &TYPE_ADDER,
        &LAND_SETTER,
        &LAND_ADDER,
        &CHOSEN_ROCK,
        &RED_CREATURE,
        &GREEN_CREATURE,
        &DUAL_LAND,
        &HAND_SIZED,
    ]);

    const EXTRA_DECK: &[(u8, &str)] = &[
        (4, "Test Color Setter"),
        (4, "Test Type Adder"),
        (4, "Test Land Setter"),
        (4, "Test Land Adder"),
        (4, "Test Chosen Rock"),
        (4, "Test Red Creature"),
        (4, "Test Green Creature"),
        (4, "Test Dual Land"),
        (4, "Test Hand Sized"),
        (4, "Test Dual Land"),
    ];

    fn extra_game() -> (GameTable, State, Seat) {
        let t =
            GameTable::new(Format::CONSTRUCTED, &EXTRA_CARDS, [EXTRA_DECK, EXTRA_DECK]).unwrap();
        let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
        begin(&t, &mut s);
        let p = s.turn().starting_player();
        (t, s, p)
    }

    fn put_on_battlefield(t: &GameTable, s: &mut State, player: Seat, name: &str) -> Slot {
        let slot = to_hand(t, s, player, name);
        s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
            .unwrap();
        layers::refresh(s, t, &mut Sink::off()).unwrap();
        slot
    }

    /// `Modification::Chosen { kind: Color, set: true }` replaces the affected creature's color,
    /// and a permanent with no chosen value skips the modification without panicking.
    #[test]
    fn chosen_color_set_replaces_colors_and_absent_choice_skips() {
        let (t, mut s, p) = extra_game();
        let mut x = Scratch::new();
        let red_creature = put_on_battlefield(&t, &mut s, p, "Test Red Creature");
        assert_eq!(s.colors(&t, red_creature), Colors::RED);

        // Placed directly on the battlefield without a choice: no panic, no change.
        let unchosen = put_on_battlefield(&t, &mut s, p, "Test Color Setter");
        assert_eq!(s.chosen(unchosen), None);
        assert_eq!(s.colors(&t, red_creature), Colors::RED);

        // Cast and choose blue: replaces red with blue.
        let setter = to_hand(&t, &mut s, p, "Test Color Setter");
        let d = cast_and_pass(&t, &mut s, &mut x, setter);
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            choice_of(&d, ChosenValue::Color(Colors::BLUE)),
        );
        assert_eq!(s.colors(&t, red_creature), Colors::BLUE);
    }

    /// `Modification::Chosen { kind: CreatureType, set: false }` adds the chosen creature type
    /// while keeping the creature's printed subtypes.
    #[test]
    fn chosen_creature_type_adds_subtype_in_addition_to_other_types() {
        let (t, mut s, p) = extra_game();
        let mut x = Scratch::new();
        let adder = to_hand(&t, &mut s, p, "Test Type Adder");
        let d = cast_and_pass(&t, &mut s, &mut x, adder);
        let goblin = t
            .subtypes()
            .creature_types()
            .find(|&(_, st)| st == Subtype::Goblin)
            .unwrap()
            .0;
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            choice_of(&d, ChosenValue::CreatureType(Some(goblin))),
        );
        let subtypes = s.derived(adder).subtypes;
        assert!(subtypes.contains(t.subtypes(), Subtype::Construct));
        assert!(subtypes.contains(t.subtypes(), Subtype::Goblin));
    }

    /// `Modification::Chosen { kind: BasicLandType, set: true }` replaces land types and removes
    /// printed abilities (CR 305.7), while `set: false` adds the basic land type and keeps them.
    #[test]
    fn chosen_basic_land_type_set_vs_add() {
        let (t, mut s, p) = extra_game();
        let mut x = Scratch::new();
        let land = put_on_battlefield(&t, &mut s, p, "Test Dual Land");
        assert_eq!(s.intrinsic_mana(&t, land), (1 << 1) | (1 << 3)); // U | R

        // Adding Plains (index 0) keeps Island, Mountain, and the printed {C} ability.
        let adder = to_hand(&t, &mut s, p, "Test Land Adder");
        let d = cast_and_pass(&t, &mut s, &mut x, adder);
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            choice_of(&d, ChosenValue::BasicLandType(0)),
        );
        assert!(
            s.derived(land)
                .subtypes
                .contains(t.subtypes(), Subtype::Plains)
        );
        assert!(
            s.derived(land)
                .subtypes
                .contains(t.subtypes(), Subtype::Island)
        );
        assert_eq!(s.abilities(&t, land).count(), 1);

        // Setting Plains replaces Island and Mountain and removes the printed ability (CR 305.7).
        let setter = to_hand(&t, &mut s, p, "Test Land Setter");
        let d = cast_and_pass(&t, &mut s, &mut x, setter);
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            choice_of(&d, ChosenValue::BasicLandType(0)),
        );
        assert!(
            s.derived(land)
                .subtypes
                .contains(t.subtypes(), Subtype::Plains)
        );
        assert!(
            !s.derived(land)
                .subtypes
                .contains(t.subtypes(), Subtype::Island)
        );
        assert_eq!(s.intrinsic_mana(&t, land), 1 << 0); // W only
        assert_eq!(s.abilities(&t, land).count(), 0);
    }

    /// `Kinds::Chosen` produces one mana of the chosen color, and produces no mana when the
    /// permanent entered without a choice.
    #[test]
    fn kinds_chosen_produces_chosen_color_and_nothing_without_choice() {
        let (t, mut s, p) = extra_game();
        let mut x = Scratch::new();
        let unchosen = put_on_battlefield(&t, &mut s, p, "Test Chosen Rock");
        let red_spell = to_hand(&t, &mut s, p, "Test Red Creature");
        let green_spell = to_hand(&t, &mut s, p, "Test Green Creature");

        // With no chosen color, the rock produces no mana and cannot cast either 1-drop.
        assert_eq!(vellum_rules::mana::chosen_color(&s, unchosen), None);
        let d = decide(&t, &mut s, &mut x, &mut Replay);
        assert!(index_of(&d, cast(red_spell)).is_none());
        assert!(index_of(&d, cast(green_spell)).is_none());

        // Cast a rock and choose red: now the red creature is castable and the green is not.
        let rock = to_hand(&t, &mut s, p, "Test Chosen Rock");
        let d = cast_and_pass(&t, &mut s, &mut x, rock);
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            choice_of(&d, ChosenValue::Color(Colors::RED)),
        );
        assert_eq!(
            vellum_rules::mana::chosen_color(&s, rock),
            Some(ManaColor::Red)
        );
        let d = decide(&t, &mut s, &mut x, &mut Replay);
        assert!(index_of(&d, cast(red_spell)).is_some());
        assert!(index_of(&d, cast(green_spell)).is_none());
    }

    /// A static P/T modification counting cards in the chosen player's hand updates as that
    /// player's hand size changes (`Inputs::HAND`), and applies no penalty when no player was
    /// chosen.
    #[test]
    fn layer_amount_tracks_chosen_players_hand_size() {
        let (t, mut s, p) = extra_game();
        let mut x = Scratch::new();
        let opp = s.opponents_of(p).in_seat_order().next().unwrap();

        // Empty the opponent's hand to 2 cards before casting.
        while s.hand_size(opp) > 2 {
            let card = crate::fixture_slots(s.zone(ZoneKey::Of(opp, Zone::Hand)))
                .next()
                .unwrap();
            s.move_object(&mut Sink::off(), card, Zone::Library, Place::Top)
                .unwrap();
        }
        assert_eq!(s.hand_size(opp), 2);

        // Two-player game: "choose an opponent" is forced and asks nothing.
        let beast = to_hand(&t, &mut s, p, "Test Hand Sized");
        let _d = cast_and_pass(&t, &mut s, &mut x, beast);
        assert_eq!(s.object(beast).zone(), Zone::Battlefield);
        assert_eq!(s.chosen_player(beast), Some(opp));
        assert_eq!((s.power(&t, beast), s.toughness(&t, beast)), (5, 5));

        // Opponent gains a card in hand -> layers recompute via Inputs::HAND -> 4/4.
        let drawn = to_hand(&t, &mut s, opp, "Test Dual Land");
        layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        assert_eq!((s.power(&t, beast), s.toughness(&t, beast)), (4, 4));

        // Opponent loses that card -> back to 5/5.
        s.move_object(&mut Sink::off(), drawn, Zone::Graveyard, Place::Top)
            .unwrap();
        layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
        assert_eq!((s.power(&t, beast), s.toughness(&t, beast)), (5, 5));

        // A copy placed without a choice has no chosen player and stays 7/7.
        let unchosen = put_on_battlefield(&t, &mut s, p, "Test Hand Sized");
        assert_eq!((s.power(&t, unchosen), s.toughness(&t, unchosen)), (7, 7));
    }
}

/// "As this land enters, choose a color other than red."
static NOT_RED: CardDef = CardDef {
    name: "Test Thriving Land",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[Ability::replacing(
            &Replacement::choose_color_as_enters_other_than(vellum_card::ManaColor::Red),
        )],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// The printed color is not offered, and the other four are.
#[test]
fn a_color_other_than_red_offers_the_four_others() {
    static TABLE: CardTable = CardTable::new(&[&NOT_RED]);
    const LANDS: &[(u8, &str)] = &[(40, "Test Thriving Land")];
    let t = GameTable::new(Format::CONSTRUCTED, &TABLE, [LANDS, LANDS]).unwrap();
    let mut s = State::new(&t, 5, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let p = s.turn().starting_player();
    let mut x = Scratch::new();
    let d = decide(&t, &mut s, &mut x, &mut Replay);
    let land = (crate::fixture_slots(s.zone(ZoneKey::Of(p, Zone::Hand))))
        .next()
        .unwrap();
    let play = index_of(&d, Opt::PlayLand(land)).unwrap();
    apply(&mut s, &t, &mut x, &mut Replay, play);
    let d = decide(&t, &mut s, &mut x, &mut Replay);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::Color, p));
    let offered: Vec<_> = (0..d.len() as u16)
        .map(|i| d.candidates.option(Choice(i)))
        .collect();
    // White, blue, black and green, by number.
    assert_eq!(offered, [0, 1, 2, 4].map(|n| Some(Opt::Number(n))));
}
