//! Playing the cards of an opponent's hand ([`Governed::PlayFromHandOf`], CR 601.3) while that
//! opponent can neither cast spells nor activate abilities ([`AbilitySources::Any`], CR 602.5), with
//! a test-only spell that says what Sen Triplets does.

use vellum_card::effect::build::{change_rule, gain_life, sequence, you};
use vellum_card::prelude::{PlayerRules, card, mana};
use vellum_card::{
    AbilitySources, AlsoPays, Duration, Effect, Filter, Governed, LayerSpec, ManaRestriction,
    Modification, Objects, Players, RuleChange, SpecIx, Subject, Trigger, TriggerEvent, When,
    ZoneSet,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{Ability, CardDef, Cost, Face, ManaColor, ManaSet, TargetSpec, Types};
use crate::facade::ids::{Seat, Slot};
use crate::facade::mana::Paying;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay, Scratch,
    State, Step, apply, next,
};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY
};
const THEM: Players = Players::Target(SpecIx::new(0));

const fn this_turn(rule: &'static RuleChange) -> Effect {
    change_rule(rule, Duration::EndOfTurn)
}

/// "Choose target opponent. This turn, that player can't cast spells or activate abilities and
/// plays with their hand revealed. You may play lands and cast spells from that player's hand this
/// turn."
static TRIPLETS: CardDef = card(
    "Test Triplets",
    &[FREE.types(Types::SORCERY).abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            this_turn(&RuleChange {
                players: THEM,
                what: Governed::CastSpells(Filter::Any),
                when: When::Never,
            }),
            this_turn(&RuleChange {
                players: THEM,
                what: Governed::ActivateAbilities {
                    sources: AbilitySources::Any,
                    mana_abilities: true,
                },
                when: When::Never,
            }),
            this_turn(&RuleChange {
                players: THEM,
                what: Governed::Player(PlayerRules::HAND_REVEALED),
                when: When::AsUsual,
            }),
            this_turn(&RuleChange {
                players: Players::You,
                what: Governed::PlayFromHandOf { opponent: THEM },
                when: When::AsUsual,
            }),
        ]))])],
);
static INSTANT: CardDef = card(
    "Test Instant",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell().effect(&gain_life(you(), 1)),
        Ability::rebound(),
    ])],
);
static SORCERY: CardDef = card(
    "Test Sorcery",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 2)],
);
/// "{X}: a sorcery, with Cycling {0}."
static CYCLER: CardDef = card(
    "Test Cycler",
    &[FREE
        .cost(mana("{X}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::cycling(mana("{0}"))])],
);
/// "Plot {0}", a card with a special action.
static PLOTTED: CardDef = card(
    "Test Plotted",
    &[FREE
        .cost(mana("{9}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::plot(mana("{0}"))])],
);
/// "0: You gain 1 life." and "{T}: You gain 1 life."
static WALKER: CardDef = card(
    "Test Walker",
    &[Face {
        loyalty: Some(3),
        ..FREE.types(Types::PLANESWALKER).abilities(&[
            Ability::loyalty(0).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::TAP).effect(&gain_life(you(), 1)),
        ])
    }],
);
static OUTSIDE: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::OUTSIDE_HAND,
    also: AlsoPays::Nothing,
    rider: None,
};
/// "{T}: Add {W}. Spend this mana only to cast a spell from anywhere other than your hand."
static RELIC: CardDef = card(
    "Test Relic",
    &[FREE
        .types(Types::ARTIFACT)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&OUTSIDE)])],
);
static ONE: CardDef = card("Test One", &[FREE.cost(mana("{W}")).types(Types::SORCERY)]);
/// "Whenever you cast a spell from your hand, you gain 5 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(
            &Trigger::of(TriggerEvent::CastsFrom(Zone::Hand), Subject::A(Filter::Any))
                .whose(Players::You),
        )
        .effect(&gain_life(you(), 5))])],
);
/// "Players can't cast spells from anywhere other than their hands."
static MAGISTRATE: CardDef = card(
    "Test Magistrate",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastFromZone {
                zones: ZoneSet::OUTSIDE_HAND,
                spells: Filter::Any,
            },
            when: When::Never,
        })])],
);
/// "Instant spells you cast from your hand have cascade."
static CASCADES: CardDef = card(
    "Test Cascades",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::INSTANT),
                Filter::Owned(&Players::You),
                Filter::Whose(&Players::You),
                Filter::CastFromOwnersHand,
                Filter::InZone(Zone::Stack),
            ])),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        })])
        .grants(&[Ability::cascade()])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &TRIPLETS,
    &INSTANT,
    &SORCERY,
    &BEAR,
    &CYCLER,
    &PLOTTED,
    &WALKER,
    &RELIC,
    &ONE,
    &MAGISTRATE,
    &WATCHER,
    &CASCADES,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Triplets"),
    (4, "Test Instant"),
    (4, "Test Sorcery"),
    (4, "Test Bear"),
    (4, "Test Cycler"),
    (2, "Test Plotted"),
    (2, "Test Walker"),
    (2, "Test Relic"),
    (2, "Test One"),
    (2, "Test Magistrate"),
    (2, "Test Watcher"),
    (2, "Test Cascades"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts and resolves the spell that lets me play the cards of the other player's hand. A bear in
/// my hand is something left to do, so that no later priority of mine in the turn passes by itself.
fn take(g: &mut Game) {
    g.give(g.me, "Test Bear", Zone::Hand);
    let spell = g.give(g.me, "Test Triplets", Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.decide();
}

/// Whether the open priority offers any way to use the object in `slot`.
fn offers(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority);
    (0..d.len()).any(|i| match d.candidates.option(Choice::at(i)) {
        Some(
            Opt::Cast { slot: s, .. }
            | Opt::Activate { slot: s, .. }
            | Opt::Mana { slot: s, .. }
            | Opt::PlayLand(s),
        ) => s == slot,
        _ => false,
    })
}

#[test]
fn lands_and_spells_are_played_from_the_opponents_hand_for_the_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [land, bear, sorcery] =
        ["Test Land", "Test Bear", "Test Sorcery"].map(|n| g.give(them, n, Zone::Hand));
    let mine = g.give(me, "Test Sorcery", Zone::Hand);
    assert!(![land, bear, sorcery].into_iter().any(|s| offers(&mut g, s)));

    take(&mut g);
    assert!(g.s.knows(me, land) && g.s.knows(me, bear));
    assert!(
        [land, bear, sorcery, mine]
            .into_iter()
            .all(|s| offers(&mut g, s))
    );
    let playable = vellum_rules::playable_from_their_hand(&g.s, &g.t, me);
    assert_eq!(playable, g.s.zone(ZoneKey::Of(them, Zone::Hand)));
    assert!(vellum_rules::playable_from_their_hand(&g.s, &g.t, them).is_empty());

    // It takes my land play and enters under my control.
    g.pick(Opt::PlayLand(land));
    let second = g.give(them, "Test Land", Zone::Hand);
    assert_eq!(g.s.controller(land), me);
    assert_eq!(g.s.object(land).owner(), Some(them));
    assert!(!offers(&mut g, second), "no land play is left");

    g.pick(cast(bear));
    // A sorcery waits for the stack to be empty.
    assert!(!offers(&mut g, sorcery));
    g.pass_both();
    g.decide();
    assert_eq!(g.s.controller(bear), me);

    g.pick(cast(sorcery));
    g.pass_both();
    g.decide();
    assert!(
        g.s.zone(ZoneKey::Of(them, Zone::Graveyard))
            .contains(sorcery)
    );

    // A card put into that hand later counts too, and none after the turn.
    let later = g.give(them, "Test Instant", Zone::Hand);
    assert!(offers(&mut g, later));
    while g.s.turn().active() == me {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
    assert!(vellum_rules::playable_from_their_hand(&g.s, &g.t, me).is_empty());
}

/// An instant's rebound asks whether it was cast from "your hand", which an opponent's is not
/// (see CR 702.88a), so the card goes to its owner's graveyard.
#[test]
fn an_opponents_hand_is_not_your_hand() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, "Test Instant", Zone::Hand);
    let mine = g.give(me, "Test Instant", Zone::Hand);
    take(&mut g);
    for (spell, zone) in [(theirs, Zone::Graveyard), (mine, Zone::Exile)] {
        g.pick(cast(spell));
        g.pass_both();
        g.decide();
        assert_eq!(g.s.object(spell).zone(), zone);
    }
}

/// "Whenever you cast a spell from your hand" is about the player's own hand.
#[test]
fn casting_from_an_opponents_hand_triggers_nothing_about_your_hand() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, "Test Sorcery", Zone::Hand);
    let mine = g.give(me, "Test Sorcery", Zone::Hand);
    take(&mut g);
    g.give(me, "Test Watcher", Zone::Battlefield);
    // Each sorcery gains 1 life.
    for (spell, life) in [(theirs, 21), (mine, 27)] {
        g.pick(cast(spell));
        // Nothing can respond, so the stack resolves.
        g.decide();
        assert_eq!(g.s.player(me).life(), life);
    }
}

/// Mana for spells "from anywhere other than your hand" pays for one of theirs and not for mine,
/// and a ban on such spells stops theirs alone.
#[test]
fn a_rule_about_other_places_than_your_hand_reaches_an_opponents_hand() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, "Test One", Zone::Hand);
    let mine = g.give(me, "Test One", Zone::Hand);
    g.give(me, "Test Relic", Zone::Battlefield);
    take(&mut g);
    assert!(offers(&mut g, theirs) && !offers(&mut g, mine));
    g.pick(cast(theirs));
    assert_eq!(g.s.object(theirs).zone(), Zone::Stack);
    g.pass_both();
    g.decide();
    g.give(me, "Test Land", Zone::Battlefield);
    let [theirs, land] = ["Test Sorcery", "Test Land"].map(|n| g.give(them, n, Zone::Hand));
    assert!(offers(&mut g, theirs) && offers(&mut g, mine));
    g.give(them, "Test Magistrate", Zone::Battlefield);
    assert!(!offers(&mut g, theirs) && offers(&mut g, mine) && offers(&mut g, land));
}

#[test]
fn no_ability_of_a_card_in_that_hand_can_be_activated() {
    let mut g = game();
    let them = g.them;
    let cycler = g.give(them, "Test Cycler", Zone::Hand);
    let plotted = g.give(them, "Test Plotted", Zone::Hand);
    take(&mut g);
    let d = g.current();
    let of_cycler: Vec<Opt> = (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .filter(|opt| matches!(opt, Opt::Cast { slot, .. } | Opt::Activate { slot, .. } if *slot == cycler))
        .collect();
    assert!(matches!(of_cycler[..], [Opt::Cast { .. }]), "{of_cycler:?}");
    assert!(!offers(&mut g, plotted));
}

/// Every ability is stopped, wherever its source is: a loyalty ability, another of a permanent, a
/// mana ability and cycling. To plot a card is a special action (see CR 116.2k), which stays.
#[test]
fn a_player_who_cant_activate_abilities_keeps_special_actions_alone() {
    let mut g = game();
    let them = g.them;
    let [walker, land] = ["Test Walker", "Test Land"].map(|n| g.give(them, n, Zone::Battlefield));
    let [cycler, plotted] = ["Test Cycler", "Test Plotted"].map(|n| g.give(them, n, Zone::Hand));
    let everything = [walker, land, cycler, plotted];
    let theirs = |g: &mut Game| {
        g.main(them);
        everything.map(|s| offers(g, s))
    };
    let usual = theirs(&mut g);
    assert!(usual[0] && usual[2] && usual[3], "{usual:?}");
    let payable = |g: &Game| {
        let cost = mana("{W}");
        crate::facade::mana::payable(&g.s, &g.t, them, cost, Bitboard::EMPTY, Paying::NOTHING)
            .unwrap()
    };
    assert!(payable(&g));
    g.main(g.me);
    take(&mut g);
    assert!(!payable(&g));
    assert_eq!(theirs(&mut g), [false, false, false, true]);
}

/// Two such spells that name two opponents of a four-player game let their controller play from
/// both hands, and from the third opponent's not.
#[test]
fn each_effect_keeps_the_opponent_it_chose() {
    let t = GameTable::for_seats(
        Format::CONSTRUCTED,
        &CARDS,
        &[DECK; 4],
        &[&[] as &Decklist; 4],
    )
    .unwrap();
    let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    let me = Seat::P0;
    s.board().begin_at(1, me, TurnStep::PrecombatMain);
    let opponents: Vec<Seat> = s.opponents_of(me).in_seat_order().collect();
    let mut give = |player, name| {
        let slot = crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library)))
            .find(|&slot| s.definition_name(&t, slot) == name)
            .unwrap();
        s.board().place(slot, Zone::Hand).unwrap();
        slot
    };
    let spells = [(); 2].map(|()| give(me, "Test Triplets"));
    // Something left to do, so that the turn is not passed through.
    give(me, "Test Sorcery");
    for &opponent in &opponents {
        give(opponent, "Test Bear");
    }
    crate::facade::rederive(&mut s, &t).unwrap();
    for (spell, &opponent) in spells.into_iter().zip(&opponents) {
        let mut begun = false;
        loop {
            let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
                panic!("the game ended");
            };
            let wanted = |opt| match opt {
                Opt::Cast { slot, .. } => slot == spell,
                Opt::Player(player) => player == opponent,
                _ => false,
            };
            let options: Vec<Opt<Large>> = (0..d.len())
                .filter_map(|i| d.candidates.option(Choice::at(i)))
                .collect();
            let at = if let Some(at) = options.iter().position(|&opt| wanted(opt)) {
                begun = true;
                at
            } else if begun && s.object(spell).zone() == Zone::Graveyard {
                break;
            } else {
                options.iter().position(|&opt| opt == Opt::Pass).unwrap()
            };
            apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
        }
    }
    let playable = vellum_rules::playable_from_their_hand(&s, &t, me);
    let hand = |player| s.zone(ZoneKey::Of(player, Zone::Hand));
    assert_eq!(playable, hand(opponents[0]) | hand(opponents[1]));
    assert!(!hand(opponents[2]).is_empty());
}

/// "Spells you cast from your hand have cascade" gives it to no spell that you cast from an
/// opponent's hand, nor to one that the opponent casts from their own (see CR 702.85a).
#[test]
fn a_keyword_for_spells_from_your_hand_passes_over_an_opponents_hand() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Cascades", Zone::Battlefield);
    let mine = g.give(me, "Test Instant", Zone::Hand);
    let theirs = g.give(them, "Test Instant", Zone::Hand);
    take(&mut g);
    g.pick(cast(theirs));
    assert_eq!(g.s.stack().len(), 1);
    g.pick(cast(mine));
    // The two spells and the cascade of mine.
    assert_eq!(g.s.stack().len(), 3);

    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Cascades", Zone::Battlefield);
    let theirs = g.give(them, "Test Instant", Zone::Hand);
    g.s.board().set_priority(them);
    g.pick(cast(theirs));
    assert_eq!(g.s.stack().len(), 1);
}
