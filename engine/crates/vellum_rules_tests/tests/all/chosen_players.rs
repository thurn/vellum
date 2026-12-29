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

/// Focused tests for `ChoiceEffect::KeepSharingWithChosen`,
/// `ChoiceEffect::SacrificeFromHitThenReveal`, and the Gathering Stone look-and-decline flow.
mod combat_and_type_choices {
    use super::*;
    use vellum_card::effect::build::{
        if_then, look_at, may, may_choose, put_into_graveyard, return_to_hand, reveal, sequence,
        those, top_of_library, you,
    };
    use vellum_card::{ChoiceEffect, Condition, Filter, Subtype, Subtypes, Trigger};

    static TYPELESS: CardDef = CardDef {
        name: "Test Typeless",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            power: Some(1),
            toughness: Some(1),
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static ELF: CardDef = CardDef {
        name: "Test Elf",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            subtypes: vellum_card::SubtypeWords::new(Subtypes::of(&[Subtype::Elf])),
            keywords: vellum_card::Keywords::HASTE,
            power: Some(2),
            toughness: Some(2),
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static GOBLIN: CardDef = CardDef {
        name: "Test Goblin",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            subtypes: vellum_card::SubtypeWords::new(Subtypes::of(&[Subtype::Goblin])),
            keywords: vellum_card::Keywords::HASTE,
            power: Some(2),
            toughness: Some(2),
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static WINNOW_SPELL: CardDef = CardDef {
        name: "Test Winnow",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::SORCERY,
            abilities: &[
                Ability::spell().effect(&Effect::Choice(ChoiceEffect::KeepSharingWithChosen))
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static LOOK_THEN_TAKE: Effect = sequence(&[
        look_at(you(), top_of_library(&Players::You, 1)),
        may_choose(
            you(),
            vellum_card::Objects::Matching(&those(), Filter::Chosen(ChosenKind::CreatureType)),
            vellum_card::Prompt::new(Purpose::Look)
                .most(1)
                .places(vellum_card::Place::Hand, vellum_card::Place::None),
        ),
        reveal(those()),
        return_to_hand(those()),
        if_then(
            Condition::Not(&Condition::Did),
            &may(you(), &put_into_graveyard(top_of_library(&you(), 1))),
        ),
    ]);

    static STONE: CardDef = CardDef {
        name: "Test Stone",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::ARTIFACT,
            abilities: &[
                Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
                Ability::triggered(&Trigger::ENTERS).effect(&LOOK_THEN_TAKE),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static FURY: CardDef = CardDef {
        name: "Test Fury",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[Ability::triggered(&Trigger::combat_damage_batch(
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Players::EachPlayer,
            ))
            .effect(&Effect::Choice(ChoiceEffect::SacrificeFromHitThenReveal))],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };

    static TEST_CARDS: CardTable = CardTable::new(&[
        &TYPELESS,
        &ELF,
        &GOBLIN,
        &WINNOW_SPELL,
        &STONE,
        &FURY,
        &LAND,
    ]);

    const TEST_DECK: &[(u8, &str)] = &[
        (4, "Test Typeless"),
        (4, "Test Elf"),
        (4, "Test Goblin"),
        (4, "Test Winnow"),
        (4, "Test Stone"),
        (4, "Test Fury"),
        (16, "Test Plain Land"),
    ];

    fn setup(seats: usize) -> (GameTable, Game) {
        let decks = vec![TEST_DECK; seats];
        let sideboards: Vec<&[(u8, &str)]> = vec![&[]; seats];
        let t =
            GameTable::for_seats(Format::CONSTRUCTED, &TEST_CARDS, &decks, &sideboards).unwrap();
        let mut s = Game::deal(&t, 7, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        crate::facade::rederive(&mut s, &t).unwrap();
        (t, s)
    }

    fn put_on(
        t: &GameTable,
        s: &mut Game,
        owner: Seat,
        name: &str,
        zone: Zone,
        place: Place,
    ) -> Slot {
        let slot = crate::fixture_slots(s.zone(ZoneKey::Of(owner, Zone::Library)))
            .find(|&slot| s.definition_name(t, slot) == name)
            .unwrap();
        s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            slot,
            zone,
            place,
        )
        .unwrap();
        slot
    }

    fn pick_object(d: &Decision, slot: Slot) -> Choice {
        (0..d.len() as u16)
            .map(Choice)
            .find(|&c| {
                d.candidates.object(c) == Some(slot)
                    || matches!(d.candidates.option(c), Some(Opt::Object(o)) if o == slot)
            })
            .unwrap_or_else(|| panic!("slot {slot:?} not offered in {d:?}"))
    }

    fn offered_objects(d: &Decision) -> Vec<Slot> {
        (0..d.len() as u16)
            .filter_map(|i| {
                let c = Choice(i);
                d.candidates
                    .object(c)
                    .or_else(|| match d.candidates.option(c) {
                        Some(Opt::Object(o)) => Some(o),
                        _ => None,
                    })
            })
            .collect()
    }

    #[test]
    fn winnowing_keeps_typeless_chosen_creature_and_sacrifices_rest() {
        let (t, mut s) = setup(2);
        let mut x = Scratch::recording();
        let p0_typeless = put_on(
            &t,
            &mut s,
            Seat::P0,
            "Test Typeless",
            Zone::Battlefield,
            Place::Top,
        );
        let p0_elf = put_on(
            &t,
            &mut s,
            Seat::P0,
            "Test Elf",
            Zone::Battlefield,
            Place::Top,
        );
        let p1_elf1 = put_on(
            &t,
            &mut s,
            Seat::P1,
            "Test Elf",
            Zone::Battlefield,
            Place::Top,
        );
        let p1_elf2 = put_on(
            &t,
            &mut s,
            Seat::P1,
            "Test Elf",
            Zone::Battlefield,
            Place::Top,
        );
        let p1_goblin = put_on(
            &t,
            &mut s,
            Seat::P1,
            "Test Goblin",
            Zone::Battlefield,
            Place::Top,
        );
        let winnow = put_on(&t, &mut s, Seat::P0, "Test Winnow", Zone::Hand, Place::Top);
        crate::facade::rederive(&mut s, &t).unwrap();

        let d = cast_and_pass(&t, &mut s, &mut x, winnow);
        assert_eq!(d.player, Seat::P0);
        // Choose P0's typeless creature.
        apply(
            &mut s,
            &t,
            &mut x,
            &mut Replay,
            pick_object(&d, p0_typeless),
        );
        // Choose P1's first Elf.
        let d = decide(&t, &mut s, &mut x);
        assert_eq!(d.player, Seat::P0);
        apply(&mut s, &t, &mut x, &mut Replay, pick_object(&d, p1_elf1));
        pass(&t, &mut s, &mut x);

        assert_eq!(s.object(p0_typeless).zone(), Zone::Battlefield);
        assert_eq!(s.object(p0_elf).zone(), Zone::Graveyard);
        assert_eq!(s.object(p1_elf1).zone(), Zone::Battlefield);
        assert_eq!(s.object(p1_elf2).zone(), Zone::Battlefield);
        assert_eq!(s.object(p1_goblin).zone(), Zone::Graveyard);
    }

    #[test]
    fn gathering_stone_declining_matching_top_card_offers_graveyard_and_can_decline_both() {
        let (t, mut s) = setup(2);
        let mut x = Scratch::recording();
        let top_elf = put_on(&t, &mut s, Seat::P0, "Test Elf", Zone::Library, Place::Top);
        let stone = put_on(&t, &mut s, Seat::P0, "Test Stone", Zone::Hand, Place::Top);
        crate::facade::rederive(&mut s, &t).unwrap();

        let d = cast_and_pass(&t, &mut s, &mut x, stone);
        assert_eq!(d.prompt.purpose, Purpose::CreatureType);
        let elf_num = t
            .subtypes()
            .creature_types()
            .find(|&(_, st)| st == Subtype::Elf)
            .expect("Elf in game subtype catalog")
            .0;
        let elf_choice = (0..d.len() as u16)
            .map(Choice)
            .find(|&c| {
                matches!(
                    d.candidates.option(c),
                    Some(Opt::Number(n))
                        if ChosenValue::<Large>::of_number(ChosenKind::CreatureType, n as u8)
                            == Some(ChosenValue::CreatureType(Some(elf_num)))
                )
            })
            .expect("Elf creature type offered");
        apply(&mut s, &t, &mut x, &mut Replay, elf_choice);

        // Top card matches Elf: offer putting into hand (YesNo about top_elf). Decline it.
        let d = pass(&t, &mut s, &mut x);
        assert_eq!(d.prompt.purpose, Purpose::Look);
        assert_eq!(d.about, crate::facade::Bitboard::single(top_elf));
        let decline = index_of(&d, Opt::No)
            .or_else(|| index_of(&d, Opt::Done))
            .expect("decline hand offered");
        apply(&mut s, &t, &mut x, &mut Replay, decline);

        // Declining the match must still offer putting the card into the graveyard.
        let d = decide(&t, &mut s, &mut x);
        assert_ne!(
            d.kind,
            DecisionKind::Priority,
            "graveyard choice should be offered"
        );
        let decline_gy = index_of(&d, Opt::No)
            .or_else(|| index_of(&d, Opt::Done))
            .expect("decline graveyard offered");
        apply(&mut s, &t, &mut x, &mut Replay, decline_gy);
        pass(&t, &mut s, &mut x);

        assert_eq!(s.object(top_elf).zone(), Zone::Library);
    }

    #[test]
    #[allow(clippy::too_many_lines, reason = "drives full 3-player combat")]
    fn descendants_fury_groups_by_damaged_player_and_excludes_removed_attacker() {
        let (t, mut s) = setup(3);
        let mut x = Scratch::recording();
        let fury = put_on(&t, &mut s, Seat::P0, "Test Fury", Zone::Hand, Place::Top);
        let elf_a = put_on(
            &t,
            &mut s,
            Seat::P0,
            "Test Elf",
            Zone::Battlefield,
            Place::Top,
        );
        let elf_b = put_on(
            &t,
            &mut s,
            Seat::P0,
            "Test Elf",
            Zone::Battlefield,
            Place::Top,
        );
        let gob_c = put_on(
            &t,
            &mut s,
            Seat::P0,
            "Test Goblin",
            Zone::Battlefield,
            Place::Top,
        );
        let _lib_elf = put_on(
            &t,
            &mut s,
            Seat::P0,
            "Test Elf",
            Zone::Library,
            Place::Bottom,
        );
        crate::facade::rederive(&mut s, &t).unwrap();
        cast_and_pass(&t, &mut s, &mut x, fury);
        assert_eq!(
            s.object(fury).zone(),
            Zone::Battlefield,
            "Fury must be on battlefield"
        );
        s.board().set_step(TurnStep::DeclareAttackers);
        crate::facade::rederive(&mut s, &t).unwrap();

        // Declare elf_a and elf_b attacking P1, gob_c attacking P2.
        let mut declared = Vec::new();
        let mut current = None;
        let mut next_decision = loop {
            let d = decide(&t, &mut s, &mut x);
            match d.kind {
                DecisionKind::Attacker => {
                    let next_attacker = [elf_a, elf_b, gob_c]
                        .into_iter()
                        .find(|slot| !declared.contains(slot))
                        .and_then(|slot| index_of(&d, Opt::attack(slot)).map(|c| (slot, c)));
                    if let Some((slot, c)) = next_attacker {
                        current = Some(slot);
                        declared.push(slot);
                        apply(&mut s, &t, &mut x, &mut Replay, c);
                    } else {
                        let done = index_of(&d, Opt::Done).expect("done attacking");
                        apply(&mut s, &t, &mut x, &mut Replay, done);
                    }
                }
                DecisionKind::AttackTarget => {
                    let target = if current == Some(gob_c) {
                        Seat::P2
                    } else {
                        Seat::P1
                    };
                    let pick = index_of(&d, Opt::AttackPlayer(target)).unwrap_or_else(|| Choice(0));
                    apply(&mut s, &t, &mut x, &mut Replay, pick);
                }
                DecisionKind::Priority if s.stack().is_empty() => {
                    let pass_c = index_of(&d, Opt::Pass).expect("pass priority");
                    apply(&mut s, &t, &mut x, &mut Replay, pass_c);
                }
                _ => break d,
            }
        };
        assert_eq!(declared.len(), 3, "all three attackers must be declared");

        // Remove elf_a before P1's trigger resolves!
        s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            elf_a,
            Zone::Graveyard,
            Place::Top,
        )
        .unwrap();
        crate::facade::rederive(&mut s, &t).unwrap();

        // Resolve both triggers; each offers only the surviving attacker(s) for that player.
        let mut seen_groups: Vec<Vec<Slot>> = Vec::new();
        for i in 0..2 {
            let d = if i == 0 {
                next_decision.clone()
            } else {
                pass(&t, &mut s, &mut x)
            };
            let d = if d.prompt.purpose == Purpose::Sacrifice {
                d
            } else {
                apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
                pass(&t, &mut s, &mut x)
            };
            assert_eq!(d.prompt.purpose, Purpose::Sacrifice, "got {d:?}");
            let group = if d.kind == DecisionKind::YesNo {
                crate::fixture_slots(d.about).collect()
            } else {
                offered_objects(&d)
            };
            seen_groups.push(group.clone());
            // Decline the sacrifice to inspect both groups cleanly.
            let decline = index_of(&d, Opt::No)
                .or_else(|| index_of(&d, Opt::Done))
                .expect("decline sacrifice offered");
            apply(&mut s, &t, &mut x, &mut Replay, decline);
            if i == 0 {
                next_decision = pass(&t, &mut s, &mut x);
            }
        }
        assert!(
            seen_groups.contains(&vec![elf_b]),
            "expected P1 group [elf_b], got {seen_groups:?}"
        );
        assert!(
            seen_groups.contains(&vec![gob_c]),
            "expected P2 group [gob_c], got {seen_groups:?}"
        );
    }
}
