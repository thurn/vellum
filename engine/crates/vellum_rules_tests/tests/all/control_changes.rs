//! Abilities that trigger when an opponent gains control of a permanent from their controller,
//! where the permanent that has the ability changes control too (CR 603.10d): "Abilities that
//! trigger when a player loses control of an object or when a player’s opponent gains control
//! of an object from that player look back in time." A test-only creature says "Whenever an
//! opponent gains control of a permanent from you, you gain 1 life," as Zidane, Tantalus
//! Thief's last ability makes a Treasure, and a test-only sorcery takes every creature.
//!
//! Also an exchange of control of two targets, the second of which "shares a card type with" the
//! first, as Daring Thief says: which pairs are offered (see CR 601.2c), and what happens when
//! one of them has changed before the exchange (see CR 608.2b and see CR 701.12a).
//!
//! Also control of a player while they play one card and while that spell resolves, as Word of
//! Command says (see CR 724.2): who answers their questions, and when that ends.

use vellum_card::effect::build::{
    cards_in, choose, control_player_as_it_resolves, control_player_until_resolved,
    exchange_control, gain_life, may, modify, must_play_with_lands_mana, nonland, nth_target,
    permanents, return_to_hand, sequence, target, target_player, those, you, yours,
};
use vellum_card::{
    AlsoPays, Duration, Effect, Filter, ManaColor, ManaRestriction, ManaSet, Modification, Players,
    Prompt, Purpose, StackEffect, Subtype, Subtypes, Supertypes, TargetChange, TargetKind,
    TargetSpec, ZoneSet,
};

use super::LAND;
use super::cast::{BEAR, Game, cast, index_of, object_index};
use crate::facade::card::{Ability, CardDef, Face, Subject, Trigger, Types};
use crate::facade::ids::Slot;
use crate::facade::profile::Profile;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decision, Decklist, Opt};

static WARDEN: CardDef = vellum_card::definition::card(
    "Test Warden",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 4)
        .abilities(&[Ability::triggered(&Trigger::control_changes(
            Subject::A(Filter::Any),
            Players::EachOpponent,
            Players::You,
        ))
        .effect(&gain_life(you(), 1))])],
);

/// "Gain control of all creatures your opponents control until end of turn."
static SEIZE: CardDef = vellum_card::definition::card(
    "Test Seize",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::Control],
            Duration::EndOfTurn,
        ))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &WARDEN, &SEIZE]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (6, BEAR.name),
    (2, WARDEN.name),
    (2, SEIZE.name),
];

/// The player who loses two creatures has one trigger for each, the one with the ability among
/// them, and gains 2 life. When the creatures go back in the cleanup step, the player who took
/// them had the ability, so that player has the two triggers and gains 2 life too.
#[test]
fn the_player_who_loses_the_permanent_with_the_ability_has_its_trigger() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let warden = g.give(them, WARDEN.name, Zone::Battlefield);
    let bear = g.give(them, BEAR.name, Zone::Battlefield);
    let seize = g.give(me, SEIZE.name, Zone::Hand);
    let life = |g: &Game| [g.s.player(me).life(), g.s.player(them).life()];
    let [mine, theirs] = life(&g);

    g.pick(cast(seize));
    while g.s.turn().active() == me {
        g.decide();
        g.choose(Choice(0));
    }
    for creature in [warden, bear] {
        assert_eq!(g.s.controller(creature), them);
    }
    assert_eq!(life(&g), [mine + 2, theirs + 2]);
}

/// "You may exchange control of target nonland permanent you control and target permanent an
/// opponent controls that shares a card type with it."
static TRADE: CardDef = vellum_card::definition::card(
    "Test Trade",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[nonland(), yours()])),
                TargetSpec::permanent(Filter::Whose(&Players::EachOpponent))
                    .sharing_card_type_with(0),
            ])
            .effect(&may(you(), &exchange_control(target(), nth_target(1))))])],
);

/// "Target permanent becomes an enchantment and loses all other card types."
static ENSHRINE: CardDef = vellum_card::definition::card(
    "Test Enshrine",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&modify(
                target(),
                &[Modification::SetTypes(Types::ENCHANTMENT)],
                Duration::Indefinite,
            ))])],
);

/// "Return target permanent to its owner's hand."
static BOUNCE: CardDef = vellum_card::definition::card(
    "Test Bounce",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&return_to_hand(target()))])],
);

/// "Gain control of target permanent."
static TAKE: CardDef = vellum_card::definition::card(
    "Test Take",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            ))])],
);

/// "You may choose new targets for target spell."
static SWERVE: CardDef = vellum_card::definition::card(
    "Test Swerve",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChooseNew,
            }))])],
);

const ROCK_FACE: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::ARTIFACT)
    .supertypes(Supertypes::LEGENDARY)
    .subtypes(Subtypes::of(&[Subtype::Equipment]));
static ROCK: CardDef = vellum_card::definition::card("Test Rock", &[ROCK_FACE]);
static OTHER_ROCK: CardDef = vellum_card::definition::card("Test Other Rock", &[ROCK_FACE]);

/// It has a supertype and a subtype of [`ROCK`]'s, and no card type of it.
static SHRINE: CardDef =
    vellum_card::definition::card("Test Shrine", &[ROCK_FACE.types(Types::ENCHANTMENT)]);
static GOLEM: CardDef = vellum_card::definition::card(
    "Test Golem",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .power_toughness(3, 3)],
);
static GROVE: CardDef = vellum_card::definition::card(
    "Test Grove",
    &[Face::EMPTY
        .types(Types::LAND.union(Types::CREATURE))
        .power_toughness(1, 1)],
);
static KIN: CardDef = vellum_card::definition::card(
    "Test Kin",
    &[ROCK_FACE.types(Types::ENCHANTMENT.union(Types::KINDRED))],
);
static KIN_ROCK: CardDef = vellum_card::definition::card(
    "Test Kin Rock",
    &[ROCK_FACE.types(Types::ARTIFACT.union(Types::KINDRED))],
);

static TRADED: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &TRADE,
    &ENSHRINE,
    &BOUNCE,
    &TAKE,
    &SWERVE,
    &ROCK,
    &OTHER_ROCK,
    &SHRINE,
    &GOLEM,
    &GROVE,
    &KIN,
    &KIN_ROCK,
]);
const TRADED_DECK: &Decklist = &[
    (20, LAND.name),
    (2, BEAR.name),
    (1, TRADE.name),
    (1, ENSHRINE.name),
    (1, BOUNCE.name),
    (1, TAKE.name),
    (1, SWERVE.name),
    (1, ROCK.name),
    (1, OTHER_ROCK.name),
    (1, SHRINE.name),
    (1, GOLEM.name),
    (1, GROVE.name),
    (1, KIN.name),
    (1, KIN_ROCK.name),
];

/// A game with [`TRADE`] in my hand and `mine` and `theirs` on the battlefield.
fn trading<const M: usize, const T: usize>(
    mine: [&CardDef; M],
    theirs: [&CardDef; T],
) -> (Game, Slot, [Slot; M], [Slot; T]) {
    let mut g = Game::with(&TRADED, TRADED_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let trade = g.give(me, TRADE.name, Zone::Hand);
    let mine = mine.map(|card| g.give(me, card.name, Zone::Battlefield));
    let theirs = theirs.map(|card| g.give(them, card.name, Zone::Battlefield));
    (g, trade, mine, theirs)
}

fn offers(d: &Decision, slot: Slot) -> bool {
    object_index(d, slot).is_some() || index_of(d, Opt::Object(slot)).is_some()
}

/// The objects that the spell at the bottom of the stack targets.
fn targets(g: &Game) -> Vec<Slot> {
    let targets = g.s.stack()[0].targets.as_slice();
    (targets.iter().filter_map(|target| target.as_object()))
        .map(|object| object.slot)
        .collect()
}

/// Casts the free instant named `name` on `at` in response, and resolves it.
fn respond(g: &mut Game, name: &str, at: Slot) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    if g.s
        .stack()
        .last()
        .is_some_and(|entry| entry.targets.is_empty())
    {
        g.pick_object(at);
    }
    g.pass_both();
}

/// One card type in common is enough, and a land may be the second target. Only a permanent with
/// a partner is offered as the first.
#[test]
fn an_artifact_creature_pairs_by_either_type_and_only_with_a_partner() {
    let (mut g, trade, [golem, rock, _shrine], [grove, bear]) =
        trading([&GOLEM, &ROCK, &SHRINE], [&GROVE, &BEAR]);
    g.pick(cast(trade));
    // Only the Golem shares a card type with something of theirs, so it is no question.
    let d = g.current();
    assert_eq!(targets(&g), [golem]);
    assert!(
        !offers(&d, rock) && offers(&d, grove) && offers(&d, bear),
        "{d:?}"
    );
    g.pick_object(grove);
    g.pass_both();
    g.pick(Opt::Yes);
    assert_eq!(g.s.controller(golem), g.them);
    assert_eq!(g.s.controller(grove), g.me);
    assert_eq!(g.s.controller(bear), g.them);
}

/// The second target is chosen for the first one chosen, whatever the others could pair with.
#[test]
fn the_second_target_shares_a_type_with_the_first_one_chosen() {
    let (mut g, trade, [rock, bear], [golem, other, grove]) =
        trading([&ROCK, &BEAR], [&GOLEM, &OTHER_ROCK, &GROVE]);
    g.pick(cast(trade));
    let d = g.current();
    assert!(offers(&d, rock) && offers(&d, bear), "{d:?}");
    g.pick_object(rock);
    let d = g.current();
    assert!(offers(&d, golem) && offers(&d, other), "{d:?}");
    assert!(!offers(&d, grove) && !offers(&d, bear), "{d:?}");
}

/// Supertypes and subtypes are no card types (see CR 205.2b), and my own land creature is no
/// first target.
#[test]
fn a_shared_subtype_or_supertype_alone_is_no_pair() {
    let (mut g, trade, _, _) = trading([&ROCK, &GROVE], [&SHRINE, &BEAR]);
    assert!(!g.offers_cast(trade));
    let (mut g, trade, _, _) = trading([&KIN], [&ROCK]);
    assert!(!g.offers_cast(trade));
    // Kindred is a card type (see CR 300.1).
    let (mut g, trade, [kin], [rock]) = trading([&KIN], [&KIN_ROCK]);
    g.pick(cast(trade));
    assert_eq!(targets(&g), [kin, rock]);
}

/// The player may decline, and then neither permanent moves.
#[test]
fn a_declined_exchange_moves_nothing() {
    let (mut g, trade, [mine], [theirs]) = trading([&ROCK], [&GOLEM]);
    g.pick(cast(trade));
    g.pass_both();
    g.pick(Opt::No);
    assert_eq!(g.s.controller(mine), g.me);
    assert_eq!(g.s.controller(theirs), g.them);
}

/// Whichever of the two stops sharing a type, leaves, or changes control first, the exchange
/// can't be completed, so no part of it happens and nobody is asked (CR 701.12a): "if the entire
/// exchange can't be completed, no part of the exchange occurs."
#[test]
fn one_target_that_no_longer_fits_stops_the_whole_exchange() {
    for (response, on_mine) in [
        (ENSHRINE.name, true),
        (ENSHRINE.name, false),
        (BOUNCE.name, true),
        (BOUNCE.name, false),
        (TAKE.name, false),
    ] {
        let (mut g, trade, [mine], [theirs]) = trading([&ROCK], [&GOLEM]);
        g.pick(cast(trade));
        assert_eq!(targets(&g), [mine, theirs]);
        respond(&mut g, response, if on_mine { mine } else { theirs });
        g.pass_both();
        assert!(!g.is_paused(), "{response}");
        assert!(g.s.stack().is_empty(), "{response}");
        if g.s.object(mine).zone() == Zone::Battlefield {
            assert_eq!(g.s.controller(mine), g.me, "{response}");
        }
        if g.s.object(theirs).zone() == Zone::Battlefield {
            let taken = response == TAKE.name;
            let holder = if taken { g.me } else { g.them };
            assert_eq!(g.s.controller(theirs), holder, "{response}");
        }
    }
}

/// Both targets may change type together: they are compared as they are now (see CR 608.2b).
#[test]
fn the_pair_is_compared_by_its_types_on_resolution() {
    let (mut g, trade, [mine], [theirs]) = trading([&ROCK], [&GOLEM]);
    g.pick(cast(trade));
    respond(&mut g, ENSHRINE.name, mine);
    let second = g.give(g.them, ENSHRINE.name, Zone::Hand);
    g.choose(Choice(0));
    g.pick(cast(second));
    g.pick_object(theirs);
    g.pass_both();
    g.pass_both();
    g.pick(Opt::Yes);
    assert_eq!(g.s.controller(mine), g.them);
    assert_eq!(g.s.controller(theirs), g.me);
}

/// Daring Thief's ruling: "you can change the targets only such that the final set of targets is
/// still legal", and "The two new targets can share a different card type than the two original
/// targets did."
#[test]
fn new_targets_must_share_a_type_too() {
    let (mut g, trade, [rock, bear], [other, grove]) =
        trading([&ROCK, &BEAR], [&OTHER_ROCK, &GROVE]);
    let swerve = g.give(g.me, SWERVE.name, Zone::Hand);
    g.pick(cast(trade));
    g.pick_object(rock);
    assert_eq!(targets(&g), [rock, other]);
    g.pick(cast(swerve));
    g.pass_both();
    g.pick(Opt::Object(bear));
    // Their rock shares no type with the Bear, so the second target has to follow it.
    if targets(&g) != [bear, grove] {
        let d = g.current();
        assert!(offers(&d, grove) && !offers(&d, other), "{d:?}");
        g.pick(Opt::Object(grove));
    }
    assert_eq!(targets(&g), [bear, grove]);
    g.pass_both();
    g.pick(Opt::Yes);
    assert_eq!(g.s.controller(bear), g.them);
    assert_eq!(g.s.controller(grove), g.me);
    assert_eq!(g.s.controller(rock), g.me);
}

/// A permanent I took from its owner is one I control, and it goes back to them for theirs.
#[test]
fn a_borrowed_permanent_may_be_traded() {
    let (mut g, trade, [], [golem, bear]) = trading([], [&GOLEM, &BEAR]);
    assert!(!g.offers_cast(trade));
    respond(&mut g, TAKE.name, golem);
    assert_eq!(g.s.controller(golem), g.me);
    g.pick(cast(trade));
    assert_eq!(targets(&g), [golem, bear]);
    g.pass_both();
    g.pick(Opt::Yes);
    assert_eq!(g.s.controller(golem), g.them);
    assert_eq!(g.s.controller(bear), g.me);
}

/// "Choose a card in target opponent's hand. You control that player until this finishes resolving.
/// The player plays that card if able. If it is cast as a spell, you control the player while that
/// spell is resolving."
static COMMAND: CardDef = vellum_card::definition::card(
    "Test Command",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Look).most(1),
                ),
                control_player_until_resolved(target_player()),
                must_play_with_lands_mana(target_player(), those()),
                control_player_as_it_resolves(target_player()),
            ]))])],
);

/// "You may gain 1 life."
static OFFER: CardDef = vellum_card::definition::card(
    "Test Offer",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&may(you(), &gain_life(you(), 1)))])],
);

/// "Counter target spell."
static REFUSE: CardDef = vellum_card::definition::card(
    "Test Refuse",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&Effect::Counter(target()))])],
);

/// "{T}: Add {C}{C}."
static TWIN_LAND: CardDef = vellum_card::definition::card(
    "Test Twin Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])],
);

/// "{T}: Add {C}{C}. Spend this mana only to cast artifact spells."
static WORKSHOP: CardDef = vellum_card::definition::card(
    "Test Workshop",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(
                &ManaRestriction {
                    cast: Filter::Types(Types::ARTIFACT),
                    from: ZoneSet::ALL,
                    also: AlsoPays::Nothing,
                    rider: None,
                },
            ),
        ])],
);

/// An artifact that costs {1}, and one that costs {2}.
static ONE_DROP: CardDef = vellum_card::definition::card(
    "Test One Drop",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::generic(1))
        .types(Types::ARTIFACT)],
);
static TWO_DROP: CardDef = vellum_card::definition::card(
    "Test Two Drop",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::generic(2))
        .types(Types::ARTIFACT)],
);

static COMMANDED: CardTable = CardTable::new(&[
    &LAND, &COMMAND, &OFFER, &REFUSE, &TWIN_LAND, &WORKSHOP, &ONE_DROP, &TWO_DROP,
]);
const COMMANDED_DECK: &Decklist = &[
    (30, LAND.name),
    (2, COMMAND.name),
    (4, OFFER.name),
    (2, REFUSE.name),
    (1, TWIN_LAND.name),
    (1, WORKSHOP.name),
    (1, ONE_DROP.name),
    (1, TWO_DROP.name),
];

/// A game in which I have made them cast the sorcery they hold, on my turn.
fn commanded() -> (Game, Slot) {
    let mut g = Game::with(&COMMANDED, COMMANDED_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let command = g.give(me, COMMAND.name, Zone::Hand);
    let offer = g.give(them, OFFER.name, Zone::Hand);
    g.pick(cast(command));
    g.pass_both();
    assert_eq!(g.s.object(offer).zone(), Zone::Stack);
    (g, offer)
}

/// I answer what their spell asks as it resolves, and nothing of theirs once it has.
#[test]
fn a_commanded_spell_asks_whoever_commanded_it() {
    let (mut g, offer) = commanded();
    let (me, them) = (g.me, g.them);
    // The spell is theirs, and between the two resolutions they decide for themselves.
    assert_eq!(g.s.stack()[0].controller(), them);
    assert_eq!(g.s.decider(them), them);
    let life = g.s.player(them).life();
    g.pass_both();
    let d = g.current();
    assert_eq!((d.player, d.decider), (them, me), "{d:?}");
    g.pick(Opt::Yes);
    assert!(g.s.player(them).life() > life);
    assert_eq!(g.s.object(offer).zone(), Zone::Graveyard);
    assert_eq!(g.s.decider(them), them);
    assert!(g.s.effects().is_empty());
}

/// A commanded spell that is countered never resolves, so the control waiting for it ends with it
/// and their next spell is their own.
#[test]
fn a_countered_spell_takes_the_control_of_its_player_with_it() {
    let (mut g, _) = commanded();
    let (me, them) = (g.me, g.them);
    let refuse = g.give(me, REFUSE.name, Zone::Hand);
    g.pick(cast(refuse));
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert!(g.s.effects().is_empty());
    let own = g.give(them, OFFER.name, Zone::Hand);
    g.main(them);
    g.pick(cast(own));
    g.pass_both();
    let d = g.current();
    assert_eq!((d.player, d.decider), (them, them), "{d:?}");
}

/// "Only if mana they produce is spent to ... play that card": a land that makes {C}{C} pays for
/// {2} and not for {1}, whether or not its mana is restricted, which floats apart from other mana.
/// A card that can't be paid for that way stays in hand.
#[test]
fn a_commanded_player_leaves_no_mana_over() {
    for land in [&TWIN_LAND, &WORKSHOP] {
        for (card, is_cast) in [(&ONE_DROP, false), (&TWO_DROP, true)] {
            let mut g = Game::with(&COMMANDED, COMMANDED_DECK, Profile::EXACT);
            let (me, them) = (g.me, g.them);
            let command = g.give(me, COMMAND.name, Zone::Hand);
            let land = g.give(them, land.name, Zone::Battlefield);
            let card = g.give(them, card.name, Zone::Hand);
            g.pick(cast(command));
            g.pass_both();
            assert_eq!(g.s.object(land).is_tapped(), is_cast);
            let zone = if is_cast { Zone::Stack } else { Zone::Hand };
            assert_eq!(g.s.object(card).zone(), zone);
        }
    }
}
