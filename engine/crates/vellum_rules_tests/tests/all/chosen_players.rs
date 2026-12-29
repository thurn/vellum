//! A player a permanent chooses as it enters, and "the chosen player" its other abilities read
//! back (see CR 607.2d): every player for "choose a player", the chooser's opponents for
//! "choose an opponent", and nobody once the chosen player has left the game (CR 800.4a).
//! Three seats need the large layout, so every game here is large.

use vellum_card::{
    Amount, ChosenKind, Cost, Effect, Governed, PlayerRules, Players, Recipients, RuleChange, When,
};
use vellum_kernel::chosen::ChosenValue;

use crate::facade::card::{Ability, CardDef, Castings, Face, FaceIx, Purpose, Replacement, Types};
use crate::facade::state::{Pending, TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::zones::drawing;
use crate::facade::{
    CardTable, Choice, DecisionKind, GameTable, Large, Opt, Profile, Replay, Scratch, Seat, State,
    Step, apply, concede, next,
};
use vellum_kernel::format::Format;

use super::chosen::LAND;

type Game = State<Large>;
type Slot = <Large as crate::facade::Layout>::Slot;
type Decision = crate::facade::Decision<Large>;

/// The damage "the chosen player" is dealt by the test permanents' ability.
static PING_CHOSEN: Effect = Effect::DealDamage {
    to: Recipients::Players(Players::Chosen),
    amount: Amount::Fixed(1),
};

/// "As this artifact enters, choose a player. {0}: This artifact deals 1 damage to the chosen
/// player."
static DOLL: CardDef = CardDef {
    name: "Test Doll",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Player)),
            Ability::activated(Cost::NONE).effect(&PING_CHOSEN),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "As this artifact enters, choose an opponent. {0}: This artifact deals 1 damage to the
/// chosen player."
static IDOL: CardDef = CardDef {
    name: "Test Idol",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
            Ability::activated(Cost::NONE).effect(&PING_CHOSEN),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "As this artifact enters, choose an opponent and a card name. The chosen player reveals each
/// card they draw. {0}: This artifact deals 1 damage to the chosen player."
static SPY: CardDef = CardDef {
    name: "Test Spy",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
            Ability::rule_change(&RuleChange {
                players: Players::Chosen,
                what: Governed::Player(PlayerRules::DRAWS_REVEALED),
                when: When::AsUsual,
            }),
            Ability::activated(Cost::NONE).effect(&PING_CHOSEN),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&DOLL, &IDOL, &SPY, &LAND]);

const DECK: &[(u8, &str)] = &[
    (4, "Test Doll"),
    (4, "Test Idol"),
    (4, "Test Spy"),
    (28, "Test Plain Land"),
];

/// A game of `seats` players at P0's first precombat main phase, with P0.
fn game(seats: usize) -> (GameTable, Game, Seat) {
    let decks = vec![DECK; seats];
    let sideboards: Vec<&[(u8, &str)]> = vec![&[]; seats];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = Game::deal(&t, 5, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    crate::facade::rederive(&mut s, &t).unwrap();
    (t, s, Seat::P0)
}

/// Moves a copy of `name` from `player`'s library to their hand.
fn to_hand(t: &GameTable, s: &mut Game, player: Seat, name: &str) -> Slot {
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

fn decide(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>) -> Decision {
    match next(s, t, x, &mut Replay) {
        Step::Decide(d) => d,
        Step::Over(o) => panic!("the game ended: {o:?}"),
    }
}

fn index_of(d: &Decision, opt: Opt<Large>) -> Option<Choice> {
    (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| d.candidates.option(c) == Some(opt))
}

/// Passes priority until a decision other than priority comes or the stack is empty.
fn pass(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>) -> Decision {
    loop {
        let d = decide(t, s, x);
        if d.kind != DecisionKind::Priority || s.stack().is_empty() {
            return d;
        }
        apply(s, t, x, &mut Replay, index_of(&d, Opt::Pass).unwrap());
    }
}

/// Casts `slot`, a spell with no cost, and passes until a decision other than priority comes
/// or the stack is empty.
fn cast_and_pass(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>, slot: Slot) -> Decision {
    let d = decide(t, s, x);
    let cast = Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    };
    apply(s, t, x, &mut Replay, index_of(&d, cast).expect("castable"));
    pass(t, s, x)
}

/// Activates the ping of `slot` and resolves it.
fn ping(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>, slot: Slot) {
    let d = decide(t, s, x);
    let activate = (0..d.len() as u16)
        .map(Choice)
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot: on, .. }) if on == slot)
        })
        .expect("the ping is offered");
    apply(s, t, x, &mut Replay, activate);
    pass(t, s, x);
}

/// The players a choice of a player offers.
fn offered(d: &Decision) -> Vec<Seat> {
    (0..d.len() as u16)
        .map(|i| match d.candidates.option(Choice(i)) {
            Some(Opt::Player(seat)) => seat,
            other => panic!("{other:?}"),
        })
        .collect()
}

/// "Choose a player" offers every player, the chooser first and then in turn order, and the
/// permanent remembers the one chosen; its "the chosen player" names that player.
#[test]
fn a_permanent_chooses_a_player_and_damages_the_chosen_player() {
    let (t, mut s, p) = game(2);
    let mut x = Scratch::recording();
    let doll = to_hand(&t, &mut s, p, "Test Doll");
    let d = cast_and_pass(&t, &mut s, &mut x, doll);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::ChoosePlayer, p));
    assert!(matches!(s.pending(), Pending::Resolving(_)));
    let opponent = s.opponents_of(p).in_seat_order().next().unwrap();
    assert_eq!(offered(&d), [p, opponent]);
    let pick = index_of(&d, Opt::Player(opponent)).unwrap();
    apply(&mut s, &t, &mut x, &mut Replay, pick);
    assert_eq!(s.object(doll).zone(), Zone::Battlefield);
    assert_eq!(s.chosen(doll), Some(ChosenValue::Player(opponent)));
    ping(&t, &mut s, &mut x, doll);
    assert_eq!(s.player(opponent).life(), 19);
    assert_eq!(s.player(p).life(), 20);
}

/// In a two-player game "choose an opponent" has one answer, which is taken without asking.
#[test]
fn choosing_an_opponent_asks_nothing_in_a_two_player_game() {
    let (t, mut s, p) = game(2);
    let mut x = Scratch::recording();
    let idol = to_hand(&t, &mut s, p, "Test Idol");
    let d = cast_and_pass(&t, &mut s, &mut x, idol);
    assert_ne!(d.prompt.purpose, Purpose::ChoosePlayer);
    assert_eq!(s.object(idol).zone(), Zone::Battlefield);
    let opponent = s.opponents_of(p).in_seat_order().next().unwrap();
    assert_eq!(s.chosen(idol), Some(ChosenValue::Player(opponent)));
}

/// With three players "choose an opponent" offers both opponents, in turn order from the
/// chooser. Once the chosen one has left the game, "the chosen player" is nobody, and the
/// other opponent is not dealt the damage instead.
#[test]
fn a_chosen_opponent_who_left_the_game_is_nobody() {
    let (t, mut s, p) = game(3);
    let mut x = Scratch::recording();
    let idol = to_hand(&t, &mut s, p, "Test Idol");
    let d = cast_and_pass(&t, &mut s, &mut x, idol);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::ChoosePlayer, p));
    let order: Vec<Seat> = s.players_in_turn_order_from(p, s.opponents_of(p)).collect();
    assert_eq!(order.len(), 2);
    assert_eq!(offered(&d), order);
    let (chosen, other) = (order[1], order[0]);
    let pick = index_of(&d, Opt::Player(chosen)).unwrap();
    apply(&mut s, &t, &mut x, &mut Replay, pick);
    assert_eq!(s.chosen_player(idol), Some(chosen));
    ping(&t, &mut s, &mut x, idol);
    assert_eq!(s.player(chosen).life(), 19);
    concede(&mut s, &t, &mut x, chosen);
    ping(&t, &mut s, &mut x, idol);
    assert!(!s.players().contains(chosen));
    assert_eq!(s.chosen_player(idol), None);
    assert_eq!(s.player(other).life(), 20);
    assert_eq!(s.player(p).life(), 20);
}

/// Casts Test Spy with three players and chooses the second opponent, then the first name.
fn spy(t: &GameTable, s: &mut Game, x: &mut Scratch<Large>, p: Seat) -> (Slot, Seat, Seat) {
    let spy = to_hand(t, s, p, "Test Spy");
    let d = cast_and_pass(t, s, x, spy);
    assert_eq!(d.prompt.purpose, Purpose::ChoosePlayer);
    let order = offered(&d);
    apply(
        s,
        t,
        x,
        &mut Replay,
        index_of(&d, Opt::Player(order[1])).unwrap(),
    );
    let d = decide(t, s, x);
    assert_eq!((d.prompt.purpose, d.player), (Purpose::CardName, p));
    apply(s, t, x, &mut Replay, Choice(0));
    (spy, order[1], order[0])
}

/// A permanent that chooses a player and a card name as it enters is asked both in that order,
/// and each reader finds the value of the kind it names.
#[test]
fn a_permanent_remembers_a_chosen_player_and_a_chosen_name() {
    let (t, mut s, p) = game(3);
    let mut x = Scratch::recording();
    let (spy, chosen, other) = spy(&t, &mut s, &mut x, p);
    assert_eq!(s.chosen_player(spy), Some(chosen));
    let name = s.chosen_of(spy, ChosenKind::CardName).expect("a card name");
    assert!(name.card_name(&t).is_some());
    let both: Vec<_> = s.all_chosen(spy).collect();
    assert_eq!(both, [ChosenValue::Player(chosen), name]);
    assert_eq!(s.chosen_of(spy, ChosenKind::Color), None);
    ping(&t, &mut s, &mut x, spy);
    assert_eq!((s.player(chosen).life(), s.player(other).life()), (19, 20));
}

/// "The chosen player reveals each card they draw": every player knows each card of one
/// instruction, and nobody else's draws are shown.
#[test]
fn a_chosen_player_reveals_each_card_they_draw() {
    let (t, mut s, p) = game(3);
    let mut x = Scratch::recording();
    let (_, chosen, other) = spy(&t, &mut s, &mut x, p);
    for (player, shown) in [(chosen, true), (other, false)] {
        let before: Vec<Slot> =
            crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Hand))).collect();
        drawing::draw(
            &mut crate::facade::game::Game::new(&mut s, &t, &mut x.events),
            player,
            2,
        )
        .unwrap();
        let drawn: Vec<Slot> = crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Hand)))
            .filter(|slot| !before.contains(slot))
            .collect();
        assert_eq!(drawn.len(), 2);
        for slot in drawn {
            assert_eq!(s.knows(p, slot), shown);
            assert!(s.knows(player, slot));
        }
    }
}

/// Tests for `ChoiceEffect::RevealUntilMatches`: zero colors, exhausted library, multicolor
/// card eligible for either color but never picked twice, colored land handling, choosing zero
/// matching permanents, all-matches with shuffle, and end-of-turn cast permissions.
mod reveal_until_matches {
    use super::*;
    use vellum_card::effect::build::{choose_value, permanents, permit_cast, sequence, those, you};
    use vellum_card::{
        CastTerms, ChoiceEffect, Colors, Duration, Filter, Objects, Quality, RevealSelection,
        Subtype, SubtypeWords, Subtypes,
    };

    static YOUR_PERMS: Objects = permanents(Filter::Whose(&Players::You));
    static COLORS_YOU_CONTROL: Amount = Amount::Distinct(Quality::Color, &YOUR_PERMS);
    static PERMANENT_FILTER: Filter = Filter::Types(Types::PERMANENT);
    static NONLAND_FILTER: Filter = Filter::Not(&Filter::Types(Types::LAND));
    static CHOSEN_CREATURE: Filter = Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Chosen(ChosenKind::CreatureType),
    ]);
    static YOUR_CHOSEN_CREATURES: Objects = permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Chosen(ChosenKind::CreatureType),
    ]));
    static COUNT_CHOSEN_CREATURES: Amount = Amount::Count(&YOUR_CHOSEN_CREATURES);

    static ANY_MATCHES_EFFECT: Effect = Effect::Choice(ChoiceEffect::RevealUntilMatches {
        count: &COLORS_YOU_CONTROL,
        filter: &PERMANENT_FILTER,
        take: RevealSelection::AnyMatches,
        shuffle_rest: false,
    });

    static ALL_MATCHES_EFFECT: Effect = sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        Effect::Choice(ChoiceEffect::RevealUntilMatches {
            count: &COUNT_CHOSEN_CREATURES,
            filter: &CHOSEN_CREATURE,
            take: RevealSelection::AllMatches,
            shuffle_rest: true,
        }),
    ]);

    static ONE_PER_COLOR_EFFECT: Effect = sequence(&[
        Effect::Choice(ChoiceEffect::RevealUntilMatches {
            count: &COLORS_YOU_CONTROL,
            filter: &NONLAND_FILTER,
            take: RevealSelection::OnePerColor(&YOUR_PERMS),
            shuffle_rest: true,
        }),
        permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN),
    ]);

    static REVEAL_ANY: CardDef = CardDef {
        name: "Test Reveal Any",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::SORCERY,
            abilities: &[Ability::spell().effect(&ANY_MATCHES_EFFECT)],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static REVEAL_ALL: CardDef = CardDef {
        name: "Test Reveal All",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::INSTANT,
            abilities: &[Ability::spell().effect(&ALL_MATCHES_EFFECT)],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static REVEAL_COLORS: CardDef = CardDef {
        name: "Test Reveal Colors",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::SORCERY,
            abilities: &[Ability::spell().effect(&ONE_PER_COLOR_EFFECT)],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static BLUE_PERM: CardDef = CardDef {
        name: "Test Blue Bear",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Elf])),
            colors: Colors::BLUE,
            power: Some(2),
            toughness: Some(2),
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static RED_PERM: CardDef = CardDef {
        name: "Test Red Bear",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Goblin])),
            colors: Colors::RED,
            power: Some(2),
            toughness: Some(2),
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static UR_SPELL: CardDef = CardDef {
        name: "Test UR Spell",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::SORCERY,
            colors: Colors::BLUE.union(Colors::RED),
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static GREEN_LAND: CardDef = CardDef {
        name: "Test Green Land",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::LAND,
            colors: Colors::GREEN,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static COLORLESS_ARTIFACT: CardDef = CardDef {
        name: "Test Bauble",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::ARTIFACT,
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static REVEAL_CARDS: CardTable = CardTable::new(&[
        &REVEAL_ANY,
        &REVEAL_ALL,
        &REVEAL_COLORS,
        &BLUE_PERM,
        &RED_PERM,
        &UR_SPELL,
        &GREEN_LAND,
        &COLORLESS_ARTIFACT,
        &LAND,
    ]);

    const REVEAL_DECK: &[(u8, &str)] = &[
        (2, "Test Reveal Any"),
        (2, "Test Reveal All"),
        (2, "Test Reveal Colors"),
        (3, "Test Blue Bear"),
        (2, "Test Red Bear"),
        (1, "Test UR Spell"),
        (2, "Test Green Land"),
        (2, "Test Bauble"),
        (14, "Test Plain Land"),
    ];

    fn setup() -> (GameTable, Game, Seat) {
        let decks = vec![REVEAL_DECK; 2];
        let sideboards: Vec<&[(u8, &str)]> = vec![&[]; 2];
        let t =
            GameTable::for_seats(Format::CONSTRUCTED, &REVEAL_CARDS, &decks, &sideboards).unwrap();
        let mut s = Game::deal(&t, 7, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        crate::facade::rederive(&mut s, &t).unwrap();
        (t, s, Seat::P0)
    }

    fn move_to(t: &GameTable, s: &mut Game, player: Seat, name: &str, zone: Zone) -> Slot {
        let slot = crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library)))
            .find(|&slot| s.definition_name(t, slot) == name)
            .unwrap();
        s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            slot,
            zone,
            Place::Top,
        )
        .unwrap();
        slot
    }

    fn move_slot_to(s: &mut Game, slot: Slot, zone: Zone, place: Place) {
        s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            slot,
            zone,
            place,
        )
        .unwrap();
    }

    fn slot_in_decision(d: &Decision, slot: Slot) -> Option<Choice> {
        index_of(d, Opt::Object(slot))
    }

    fn clear_library(s: &mut Game, player: Seat) {
        let slots: Vec<Slot> =
            crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library))).collect();
        for slot in slots {
            move_slot_to(s, slot, Zone::Graveyard, Place::Top);
        }
    }

    fn stack_top(s: &mut Game, slots: &[Slot]) {
        for &slot in slots.iter().rev() {
            move_slot_to(s, slot, Zone::Library, Place::Top);
        }
    }

    #[test]
    fn zero_colors_reveals_nothing() {
        let (t, mut s, p) = setup();
        let mut x = Scratch::recording();
        let opp = s.opponents_of(p).in_seat_order().next().unwrap();
        let bauble = move_to(&t, &mut s, p, "Test Bauble", Zone::Battlefield);
        assert_eq!(s.object(bauble).zone(), Zone::Battlefield);

        let any = move_to(&t, &mut s, p, "Test Reveal Any", Zone::Hand);
        let d = cast_and_pass(&t, &mut s, &mut x, any);
        assert_eq!(d.kind, DecisionKind::Priority);
        assert_eq!(s.stack().len(), 0);
        let known_any = crate::fixture_slots(s.zone(ZoneKey::Of(p, Zone::Library)))
            .filter(|&slot| s.knows(opp, slot))
            .count();
        assert_eq!(known_any, 0);

        let (t, mut s, p) = setup();
        let mut x = Scratch::recording();
        let opp = s.opponents_of(p).in_seat_order().next().unwrap();
        move_to(&t, &mut s, p, "Test Bauble", Zone::Battlefield);
        let colors = move_to(&t, &mut s, p, "Test Reveal Colors", Zone::Hand);
        let d = cast_and_pass(&t, &mut s, &mut x, colors);
        assert_eq!(d.kind, DecisionKind::Priority);
        assert_eq!(s.stack().len(), 0);
        let known_colors = crate::fixture_slots(s.zone(ZoneKey::Of(p, Zone::Library)))
            .filter(|&slot| s.knows(opp, slot))
            .count();
        assert_eq!(known_colors, 0);
    }

    #[test]
    fn exhausted_library_reveals_all_and_takes_available_matches() {
        let (t, mut s, p) = setup();
        let mut x = Scratch::recording();
        let opp = s.opponents_of(p).in_seat_order().next().unwrap();
        move_to(&t, &mut s, p, "Test Blue Bear", Zone::Battlefield);
        move_to(&t, &mut s, p, "Test Red Bear", Zone::Battlefield);
        let spell = move_to(&t, &mut s, p, "Test Reveal Any", Zone::Hand);
        let only_match = move_to(&t, &mut s, p, "Test Bauble", Zone::Hand);
        let nonmatch = move_to(&t, &mut s, p, "Test UR Spell", Zone::Hand);
        clear_library(&mut s, p);
        stack_top(&mut s, &[nonmatch, only_match]);

        let d = cast_and_pass(&t, &mut s, &mut x, spell);
        assert_eq!(d.kind, DecisionKind::ChooseUpTo);
        assert!(s.knows(opp, nonmatch));
        assert!(s.knows(opp, only_match));
        let pick = slot_in_decision(&d, only_match).expect("the lone permanent is offered");
        apply(&mut s, &t, &mut x, &mut Replay, pick);
        assert_eq!(s.object(only_match).zone(), Zone::Battlefield);
        assert_eq!(s.object(nonmatch).zone(), Zone::Library);
    }

    #[test]
    fn multicolor_card_is_eligible_for_either_color_but_never_twice() {
        // Case 1: pick the UR card for blue -> not offered again for red.
        let (t, mut s, p) = setup();
        let mut x = Scratch::recording();
        move_to(&t, &mut s, p, "Test Blue Bear", Zone::Battlefield);
        move_to(&t, &mut s, p, "Test Red Bear", Zone::Battlefield);
        let spell = move_to(&t, &mut s, p, "Test Reveal Colors", Zone::Hand);
        let ur = move_to(&t, &mut s, p, "Test UR Spell", Zone::Hand);
        let filler = move_to(&t, &mut s, p, "Test Bauble", Zone::Hand);
        clear_library(&mut s, p);
        stack_top(&mut s, &[ur, filler]);

        let d = cast_and_pass(&t, &mut s, &mut x, spell);
        assert_eq!(d.kind, DecisionKind::ChooseUpTo);
        let pick = slot_in_decision(&d, ur).expect("UR card offered for blue");
        apply(&mut s, &t, &mut x, &mut Replay, pick);
        let after = pass(&t, &mut s, &mut x);
        // After picking UR for blue, no eligible red card remains, so resolution finishes.
        assert_eq!(after.kind, DecisionKind::Priority);
        assert_eq!(s.object(ur).zone(), Zone::Exile);

        // Case 2: decline the UR card for blue -> offered for red and exiled there.
        let (t, mut s, p) = setup();
        let mut x = Scratch::recording();
        move_to(&t, &mut s, p, "Test Blue Bear", Zone::Battlefield);
        move_to(&t, &mut s, p, "Test Red Bear", Zone::Battlefield);
        let spell = move_to(&t, &mut s, p, "Test Reveal Colors", Zone::Hand);
        let ur = move_to(&t, &mut s, p, "Test UR Spell", Zone::Hand);
        let filler = move_to(&t, &mut s, p, "Test Bauble", Zone::Hand);
        clear_library(&mut s, p);
        stack_top(&mut s, &[ur, filler]);

        let d = cast_and_pass(&t, &mut s, &mut x, spell);
        assert_eq!(d.kind, DecisionKind::ChooseUpTo);
        let done = index_of(&d, Opt::Done).expect("decline blue pick");
        apply(&mut s, &t, &mut x, &mut Replay, done);
        let d2 = decide(&t, &mut s, &mut x);
        assert_eq!(d2.kind, DecisionKind::ChooseUpTo);
        let pick_red = slot_in_decision(&d2, ur).expect("UR card offered for red");
        apply(&mut s, &t, &mut x, &mut Replay, pick_red);
        assert_eq!(s.object(ur).zone(), Zone::Exile);
    }

    #[test]
    fn colored_land_counts_and_is_exilable_without_counting_as_nonland() {
        let (t, mut s, p) = setup();
        let mut x = Scratch::recording();
        let opp = s.opponents_of(p).in_seat_order().next().unwrap();
        // Controlling a colored land gives X = 1 and includes green in the eligible colors.
        move_to(&t, &mut s, p, "Test Green Land", Zone::Battlefield);
        let spell = move_to(&t, &mut s, p, "Test Reveal Colors", Zone::Hand);
        let top_green_land = move_to(&t, &mut s, p, "Test Green Land", Zone::Hand);
        let nonland = move_to(&t, &mut s, p, "Test Bauble", Zone::Hand);
        clear_library(&mut s, p);
        stack_top(&mut s, &[top_green_land, nonland]);

        let d = cast_and_pass(&t, &mut s, &mut x, spell);
        assert_eq!(d.kind, DecisionKind::ChooseUpTo);
        // Both the colored land and the nonland after it were revealed.
        assert!(s.knows(opp, top_green_land));
        assert!(s.knows(opp, nonland));
        let pick = slot_in_decision(&d, top_green_land)
            .expect("revealed colored land is eligible for green");
        apply(&mut s, &t, &mut x, &mut Replay, pick);
        assert_eq!(s.object(top_green_land).zone(), Zone::Exile);
    }

    #[test]
    fn choosing_zero_matching_permanents_bottoms_all_revealed() {
        let (t, mut s, p) = setup();
        let mut x = Scratch::recording();
        move_to(&t, &mut s, p, "Test Blue Bear", Zone::Battlefield);
        move_to(&t, &mut s, p, "Test Red Bear", Zone::Battlefield);
        let spell = move_to(&t, &mut s, p, "Test Reveal Any", Zone::Hand);
        let perm1 = move_to(&t, &mut s, p, "Test Bauble", Zone::Hand);
        let perm2 = move_to(&t, &mut s, p, "Test Bauble", Zone::Hand);
        let nonperm = move_to(&t, &mut s, p, "Test UR Spell", Zone::Hand);
        let rest = move_to(&t, &mut s, p, "Test Plain Land", Zone::Hand);
        clear_library(&mut s, p);
        stack_top(&mut s, &[nonperm, perm1, perm2, rest]);

        let d = cast_and_pass(&t, &mut s, &mut x, spell);
        assert_eq!(d.kind, DecisionKind::ChooseUpTo);
        let done = index_of(&d, Opt::Done).expect("decline all matches");
        apply(&mut s, &t, &mut x, &mut Replay, done);

        assert_eq!(s.object(perm1).zone(), Zone::Library);
        assert_eq!(s.object(perm2).zone(), Zone::Library);
        assert_eq!(s.object(nonperm).zone(), Zone::Library);
        // `rest` was not revealed, so it must now be on top of the library.
        let top = s.library_cards_from_top(p).next().unwrap();
        assert_eq!(top, rest);
    }

    #[test]
    fn all_matches_puts_matching_cards_onto_battlefield_and_exiled_card_cast_this_turn() {
        // Test AllMatches (Kindred Summons style).
        let (t, mut s, p) = setup();
        let mut x = Scratch::recording();
        move_to(&t, &mut s, p, "Test Blue Bear", Zone::Battlefield); // Elf
        let spell = move_to(&t, &mut s, p, "Test Reveal All", Zone::Hand);
        let elf = move_to(&t, &mut s, p, "Test Blue Bear", Zone::Hand);
        let goblin = move_to(&t, &mut s, p, "Test Red Bear", Zone::Hand);
        clear_library(&mut s, p);
        stack_top(&mut s, &[goblin, elf]);

        let d = cast_and_pass(&t, &mut s, &mut x, spell);
        assert_eq!(d.prompt.purpose, Purpose::CreatureType);
        let elf_idx = t
            .subtypes()
            .creature_types()
            .find(|&(_, st)| st == Subtype::Elf)
            .expect("Elf in creature types")
            .0;
        let elf_choice = (0..d.len() as u16)
            .map(Choice)
            .find(|&c| {
                matches!(d.candidates.option(c), Some(Opt::Number(n)) if n == u64::from(elf_idx))
            })
            .expect("Elf creature type choice");
        apply(&mut s, &t, &mut x, &mut Replay, elf_choice);
        assert_eq!(s.object(elf).zone(), Zone::Battlefield);
        assert_eq!(s.object(goblin).zone(), Zone::Library);

        // Test cast permission for exiled card expires at end of turn (Sanar style).
        let (t, mut s, p) = setup();
        let mut x = Scratch::recording();
        move_to(&t, &mut s, p, "Test Blue Bear", Zone::Battlefield);
        let spell = move_to(&t, &mut s, p, "Test Reveal Colors", Zone::Hand);
        let ur = move_to(&t, &mut s, p, "Test UR Spell", Zone::Hand);
        let filler = move_to(&t, &mut s, p, "Test Plain Land", Zone::Hand);
        clear_library(&mut s, p);
        stack_top(&mut s, &[ur, filler]);

        let d = cast_and_pass(&t, &mut s, &mut x, spell);
        let pick = slot_in_decision(&d, ur).expect("UR card offered");
        apply(&mut s, &t, &mut x, &mut Replay, pick);
        assert_eq!(s.object(ur).zone(), Zone::Exile);
        let d = decide(&t, &mut s, &mut x);
        let cast_ur = Opt::Cast {
            slot: ur,
            face: FaceIx::FRONT,
            costs: Castings::NONE,
        };
        assert!(
            index_of(&d, cast_ur).is_some(),
            "exiled card castable this turn"
        );
        // Pass through the end of the turn so the EndOfTurn cast permission expires.
        loop {
            let d = decide(&t, &mut s, &mut x);
            if s.turn().number() >= 2
                && s.turn().active() == p
                && s.turn().step() == TurnStep::PrecombatMain
            {
                break;
            }
            if let Some(pass_opt) = index_of(&d, Opt::Pass) {
                apply(&mut s, &t, &mut x, &mut Replay, pass_opt);
            } else {
                apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
            }
        }
        let d_next = decide(&t, &mut s, &mut x);
        assert!(
            index_of(&d_next, cast_ur).is_none(),
            "cast permission expired after end of turn"
        );
    }
}
