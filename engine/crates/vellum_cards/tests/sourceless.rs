//! End-to-end verification of every sourceless ability in [`CARDS`]: every room of every
//! dungeon, every ability of every emblem, and every ability of every player designation.
//!
//! Dungeon rooms and designations have no source object, and an emblem's is in the command
//! zone. Resolving one of the first two calls [`Resolution::source`] with `None` and triggers the
//! debug assertion
//! in `Resolution::needed_source` if any instruction requires a source object. Generated card
//! scenarios only venture into a dungeon once (reaching only its topmost room) and do not check
//! coverage of created emblems or designations, so this test walks every room and exercises
//! every emblem and designation ability automatically as the card pool grows.

use std::collections::{BTreeSet, VecDeque};

use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    become_monarch, gain_life, get_emblem, take_initiative, venture, venture_into_undercity, you,
};
use vellum_card::{
    Ability, AbilityKind, CardDef, Face, Keywords, LayerSpec, Modification, ObjectAbility, Objects,
    PlayerDesignation, Purpose, Subtype, Subtypes, Supertypes, TriggerEvent, Types, Words,
};
use vellum_cards::CARDS;
use vellum_engine::coverage::{self, address};
use vellum_engine::ids::Seat;
use vellum_engine::{
    CardTable, Choice, Decision, DecisionKind, Format, GameTable, Opt, Profile, Replay, Scratch,
    State, Step, TurnStep, Zone, apply, next, rederive, view,
};
use vellum_exhaust::invariants;

/// A basic Plains Mountain so library searches for basic lands find a card and emblems that watch
/// Mountains entering trigger. It is an artifact too, so that an emblem that targets an artifact
/// has one, and one that isn't a creature.
static BASIC_LAND: CardDef = vellum_card::definition::card(
    "Sourceless Test Plains",
    &[Face::EMPTY
        .supertypes(Supertypes::BASIC)
        .types(Types::ARTIFACT.union(Types::LAND))
        .subtypes(Subtypes::of(&[Subtype::Plains, Subtype::Mountain]))],
);

/// A zero-mana creature with every creature type so combat, creature targets, and
/// subtype-filtered emblem static abilities all have a legal creature on either side of the table.
/// Elf is also printed so cast triggers for Elf spells see it on the stack, where the
/// battlefield-only static ability below does not apply.
static CREATURE: CardDef = vellum_card::definition::card(
    "Sourceless Test Shapeshifter",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Elf]))
        .keywords(Keywords::CHANGELING)
        .power_toughness(2, 2)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddEveryCreatureType],
        })])],
);

/// A zero-mana red instant so either player can cast a spell on demand (exercising cast triggers,
/// including triggers for red instant or sorcery spells, and holding priority).
static INSTANT: CardDef = vellum_card::definition::card(
    "Sourceless Test Instant",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .colors(vellum_card::Colors::RED)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

/// A zero-mana artifact with a tap ability, for emblems that watch artifacts enter or become
/// tapped.
static ARTIFACT: CardDef = vellum_card::definition::card(
    "Sourceless Test Artifact",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(vellum_card::Cost::TAP).effect(&gain_life(you(), 1))])],
);

/// A zero-mana planeswalker of the type an emblem's "as long as you control a [type]
/// planeswalker" asks for, so that such an ability applies.
static PLANESWALKER: CardDef = vellum_card::definition::card(
    "Sourceless Test Planeswalker",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::PLANESWALKER)
        .subtypes(Subtypes::of(&[Subtype::Gideon]))
        .loyalty(5)],
);

/// A test game with the helper cards plus `extra`, started at P0's precombat main phase.
struct Harness {
    table: GameTable,
    state: State,
    scratch: Scratch,
    /// Whether the defending player blocks with the first creature offered.
    blocking: bool,
}

impl Harness {
    fn new(
        driver: &'static CardDef,
        extra_cards: &[&'static CardDef],
        sideboard: &[&'static str],
    ) -> Harness {
        let mut all_cards = vec![&BASIC_LAND, &CREATURE, &INSTANT, &ARTIFACT, driver];
        all_cards.extend_from_slice(extra_cards);
        let cards: &'static [&'static CardDef] = Box::leak(all_cards.into_boxed_slice());
        let card_table: &'static CardTable = Box::leak(Box::new(CardTable::new(cards)));
        let mut deck = vec![
            (16, BASIC_LAND.name),
            (16, CREATURE.name),
            (8, INSTANT.name),
            (4, ARTIFACT.name),
            (12, driver.name),
        ];
        // The planeswalker is in a deck only where asked for, so other games deal as before.
        if extra_cards
            .iter()
            .any(|card| card.name == PLANESWALKER.name)
        {
            deck.push((4, PLANESWALKER.name));
        }
        let deck: &'static [(u8, &'static str)] = Box::leak(deck.into_boxed_slice());
        let sb: Vec<(u8, &'static str)> = sideboard.iter().map(|&n| (1, n)).collect();
        let table = GameTable::with_sideboards(
            Format::constructed(),
            card_table,
            [deck, deck],
            [sb.as_slice(), &[]],
        )
        .expect("sourceless harness table builds");
        let mut state = State::deal(&table, 1, Profile::EXACT).expect("harness deals");
        let mut scratch = Scratch::new();
        loop {
            match next(&mut state, &table, &mut scratch, &mut Replay) {
                Step::Decide(d)
                    if d.kind == DecisionKind::Priority
                        && d.player == Seat::P0
                        && state.turn().active() == Seat::P0
                        && state.turn().step() == TurnStep::PrecombatMain =>
                {
                    break;
                }
                Step::Decide(_) => apply(&mut state, &table, &mut scratch, &mut Replay, Choice(0)),
                Step::Over(o) => panic!("harness game ended during setup: {o:?}"),
            }
        }
        let mut harness = Harness {
            table,
            state,
            scratch,
            blocking: false,
        };
        harness.seed_board();
        harness
    }

    /// Put a basic land and a Changeling creature on each player's battlefield so creature
    /// targets, permanent targets, combat, and emblem static abilities always have objects.
    fn seed_board(&mut self) {
        for seat in [Seat::P0, Seat::P1] {
            self.give(seat, BASIC_LAND.name, Zone::Battlefield);
            self.give(seat, CREATURE.name, Zone::Battlefield);
        }
        rederive(&mut self.state, &self.table).expect("rederive initial board");
        self.check("initial board");
    }

    fn give(&mut self, owner: Seat, name: &str, to: Zone) -> vellum_engine::ids::Slot {
        let slot = self
            .state
            .library(owner)
            .iter()
            .copied()
            .find(|&slot| self.state.definition_name(&self.table, slot) == name)
            .unwrap_or_else(|| panic!("{owner:?} has no {name} left in library"));
        if self.state.object(slot).zone() != to {
            self.state
                .board()
                .place(slot, to)
                .expect("moving harness card fits");
        }
        slot
    }

    fn check(&self, context: &str) {
        invariants(&self.table, &self.state)
            .unwrap_or_else(|e| panic!("invariants failed ({context}): {e}"));
    }

    fn decide(&mut self) -> Decision {
        match next(&mut self.state, &self.table, &mut self.scratch, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        }
    }

    fn choose(&mut self, choice: Choice) {
        apply(
            &mut self.state,
            &self.table,
            &mut self.scratch,
            &mut Replay,
            choice,
        );
    }

    fn pick(&mut self, d: &Decision, pred: impl FnMut(Opt) -> bool, what: &str) {
        let idx = d.candidates.options().position(pred).unwrap_or_else(|| {
            let opts: Vec<_> = d.candidates.options().collect();
            panic!(
                "no option for {what} in {:?} ({:?}): {opts:?}",
                d.kind, d.prompt.purpose
            )
        });
        self.choose(Choice(idx as u16));
    }

    /// Answer any open non-priority decision (choosing `next_room` when a dungeon branches,
    /// and otherwise picking a legal first option), and pass priority until the stack and
    /// pending triggers are empty.
    fn resolve_all(&mut self, next_room: Option<u8>, context: &str) {
        let mut steps = 0usize;
        while !self.state.stack().is_empty() || !self.state.triggers().is_empty() {
            steps += 1;
            assert!(steps < 200, "stuck resolving stack ({context})");
            let d = self.decide();
            // `decide` may silently pass the other player and finish resolving the stack; stop
            // before passing the fresh empty-stack priority away to the opponent.
            if d.kind == DecisionKind::Priority
                && self.state.stack().is_empty()
                && self.state.triggers().is_empty()
            {
                break;
            }
            match d.kind {
                DecisionKind::Priority => {
                    self.pick(&d, |opt| matches!(opt, Opt::Pass), "pass priority");
                }
                _ if d.prompt.purpose == Purpose::Room => {
                    if let Some(room) = next_room {
                        self.pick(&d, |opt| opt == Opt::Number(room), "planned room");
                    } else {
                        self.choose(Choice(0));
                    }
                }
                _ => self.choose(Choice(0)),
            }
        }
        self.check(context);
    }

    /// Cast `card_name` from `seat`'s hand (moving a copy from library to hand if needed) and
    /// resolve the resulting stack completely.
    /// P0 casts each of `cards`.
    fn cast_each(&mut self, cards: &[&'static CardDef]) {
        for card in cards {
            self.cast_and_resolve(Seat::P0, card.name, None);
        }
    }

    fn cast_and_resolve(&mut self, seat: Seat, card_name: &str, next_room: Option<u8>) {
        let already_in_hand = self
            .state
            .hand_by_definition(seat)
            .as_slice()
            .iter()
            .any(|&slot| self.state.definition_name(&self.table, slot) == card_name);
        if !already_in_hand {
            self.give(seat, card_name, Zone::Hand);
        }
        let d = self.decide();
        assert_eq!(
            d.kind,
            DecisionKind::Priority,
            "expected Priority for {card_name} at {:?} {:?}, got {:?} ({:?}); P0 emblems: {:?}",
            self.state.turn().active(),
            self.state.turn().step(),
            d.kind,
            d.prompt.purpose,
            (0..self.state.player(Seat::P0).emblems().len())
                .filter_map(|i| {
                    self.state
                        .emblem_object(Seat::P0, i)
                        .map(|o| self.state.definition_name(&self.table, o.slot))
                })
                .collect::<Vec<_>>()
        );
        assert_eq!(d.player, seat);
        let idx = d
            .candidates
            .options()
            .position(|opt| {
                matches!(
                    opt,
                    Opt::Cast { slot, .. } if self.state.definition_name(&self.table, slot) == card_name
                )
            })
            .unwrap_or_else(|| {
                let opts: Vec<_> = d.candidates.options().collect();
                panic!("no cast option for {card_name} in Priority: {opts:?}")
            });
        self.choose(Choice(idx as u16));
        self.resolve_all(next_room, card_name);
    }

    /// Like [`cast_and_resolve`], except that it does nothing when an emblem forbids `seat` from
    /// casting `card_name` (as Narset Transcendent's emblem forbids opponents' noncreature spells).
    fn try_cast_and_resolve(&mut self, seat: Seat, card_name: &str) {
        let already_in_hand = self
            .state
            .hand_by_definition(seat)
            .as_slice()
            .iter()
            .any(|&slot| self.state.definition_name(&self.table, slot) == card_name);
        if !already_in_hand {
            self.give(seat, card_name, Zone::Hand);
        }
        let d = self.decide();
        assert_eq!(d.kind, DecisionKind::Priority);
        assert_eq!(d.player, seat);
        if let Some(idx) = d.candidates.options().position(|opt| {
            matches!(
                opt,
                Opt::Cast { slot, .. } if self.state.definition_name(&self.table, slot) == card_name
            )
        }) {
            self.choose(Choice(idx as u16));
            self.resolve_all(None, card_name);
        }
    }

    /// Has P0, who has priority, activate ability `index` of the object in `slot`, and resolves it.
    fn activate_and_resolve(
        &mut self,
        slot: vellum_engine::ids::Slot,
        index: usize,
        context: &str,
    ) {
        let d = self.decide();
        let wanted = |opt| {
            matches!(opt, Opt::Activate { slot: of, ability: ObjectAbility::Own(i) }
                if of == slot && i.index() == index)
        };
        self.pick(&d, wanted, "the ability");
        self.resolve_all(None, context);
    }

    /// Has P0, who has priority in a main phase with a land in hand, play it and resolve any
    /// enters triggers.
    fn play_land_and_resolve(&mut self) {
        let d = self.decide();
        let idx = d
            .candidates
            .options()
            .position(|opt| matches!(opt, Opt::PlayLand(_)))
            .unwrap_or_else(|| {
                let opts: Vec<_> = d.candidates.options().collect();
                panic!("no PlayLand option in Priority: {opts:?}")
            });
        self.choose(Choice(idx as u16));
        self.resolve_all(None, BASIC_LAND.name);
    }

    /// Advance the game until `active`'s `step` (with an empty stack and priority for `active`),
    /// attacking for `attack_for` during the declare attackers step if requested and never
    /// blocking. Returns `false` if the game ended (for example, an emblem caused a player to lose).
    fn advance_to(&mut self, active: Seat, step: TurnStep, attack_for: Option<Seat>) -> bool {
        let mut steps = 0usize;
        loop {
            steps += 1;
            assert!(
                steps < 400,
                "stuck advancing to {active:?} {step:?} (now {:?} {:?})",
                self.state.turn().active(),
                self.state.turn().step()
            );
            let d = match next(&mut self.state, &self.table, &mut self.scratch, &mut Replay) {
                Step::Decide(d) => d,
                Step::Over(_) => return false,
            };
            if d.kind == DecisionKind::Priority
                && d.player == active
                && self.state.turn().active() == active
                && self.state.turn().step() == step
                && self.state.stack().is_empty()
            {
                self.check("reached step");
                return true;
            }
            match d.kind {
                DecisionKind::Priority => {
                    self.pick(&d, |opt| matches!(opt, Opt::Pass), "pass");
                }
                DecisionKind::Attacker if attack_for == Some(d.player) => {
                    // Pick the first attacker option if one is offered, then Done.
                    if let Some(idx) = d
                        .candidates
                        .options()
                        .position(|opt| matches!(opt, Opt::Attack { .. }))
                    {
                        self.choose(Choice(idx as u16));
                    } else if let Some(idx) = d
                        .candidates
                        .options()
                        .position(|opt| matches!(opt, Opt::Done))
                    {
                        self.choose(Choice(idx as u16));
                    } else {
                        self.choose(Choice(0));
                    }
                }
                DecisionKind::Blocker
                    if self.blocking
                        && d.candidates
                            .options()
                            .any(|opt| matches!(opt, Opt::Block(_))) =>
                {
                    self.pick(&d, |opt| matches!(opt, Opt::Block(_)), "block");
                }
                DecisionKind::Attacker | DecisionKind::Blocker => {
                    if let Some(idx) = d
                        .candidates
                        .options()
                        .position(|opt| matches!(opt, Opt::Done))
                    {
                        self.choose(Choice(idx as u16));
                    } else {
                        self.choose(Choice(0));
                    }
                }
                _ => self.choose(Choice(0)),
            }
        }
    }
}

/// Shortest room-index paths from room 0 that together visit every room of `dungeon`.
/// Any path that is a prefix of a longer path is dropped so each branch is played once.
fn dungeon_paths(dungeon: &'static CardDef) -> Vec<Vec<u8>> {
    let abilities = dungeon.front().abilities;
    let mut rooms: Vec<(&'static str, &'static [&'static str])> = Vec::new();
    for (i, ability) in abilities.iter().enumerate() {
        let Some(trigger) = ability.trigger() else {
            panic!("{}: ability {i} has no trigger", dungeon.name);
        };
        let TriggerEvent::Room(room) = trigger.event else {
            panic!("{}: ability {i} is not a room trigger", dungeon.name);
        };
        rooms.push((room.name, room.leads_to));
    }
    assert!(!rooms.is_empty(), "{}: dungeon has no rooms", dungeon.name);

    let index_of = |name: &str| -> u8 {
        rooms
            .iter()
            .position(|&(n, _)| n == name)
            .unwrap_or_else(|| panic!("{}: unknown room {name}", dungeon.name)) as u8
    };

    let mut shortest: Vec<Option<Vec<u8>>> = vec![None; rooms.len()];
    shortest[0] = Some(vec![0]);
    let mut queue = VecDeque::from([0u8]);
    while let Some(cur) = queue.pop_front() {
        let path = shortest[usize::from(cur)].clone().unwrap();
        for &next_name in rooms[usize::from(cur)].1 {
            let next_ix = index_of(next_name);
            if shortest[usize::from(next_ix)].is_none() {
                let mut next_path = path.clone();
                next_path.push(next_ix);
                shortest[usize::from(next_ix)] = Some(next_path);
                queue.push_back(next_ix);
            }
        }
    }

    let mut paths: Vec<Vec<u8>> = shortest
        .into_iter()
        .enumerate()
        .map(|(i, p)| p.unwrap_or_else(|| panic!("{}: room {i} is unreachable", dungeon.name)))
        .collect();
    // Extend any path that doesn't end at a bottommost room along its first arrow so
    // completion is also exercised, then drop prefixes of longer paths.
    for path in &mut paths {
        while let Some(&first_next) = rooms[usize::from(*path.last().unwrap())].1.first() {
            path.push(index_of(first_next));
        }
    }
    paths.sort_by_key(|p| std::cmp::Reverse(p.len()));
    let mut maximal: Vec<Vec<u8>> = Vec::new();
    for path in paths {
        if !maximal.iter().any(|longer| longer.starts_with(&path)) {
            maximal.push(path);
        }
    }
    maximal
}

#[test]
fn every_room_of_every_dungeon_resolves_without_a_source() {
    let dungeons: Vec<&'static CardDef> = CARDS
        .cards()
        .iter()
        .copied()
        .filter(|def| def.front().types.contains(Types::DUNGEON))
        .collect();
    assert!(
        !dungeons.is_empty(),
        "CARDS should contain at least one dungeon"
    );

    for dungeon in dungeons {
        let venture_effect: &'static vellum_card::Effect = if dungeon
            .front()
            .subtypes
            .read(&Words::default())
            .contains(Subtype::Undercity)
        {
            Box::leak(Box::new(venture_into_undercity(you())))
        } else {
            Box::leak(Box::new(venture(you())))
        };
        let abilities: &'static [Ability] =
            Box::leak(vec![Ability::spell().effect(venture_effect)].into_boxed_slice());
        let faces: &'static [Face] = Box::leak(
            vec![
                Face::EMPTY
                    .cost(vellum_card::ManaCost::NONE)
                    .types(Types::SORCERY)
                    .abilities(abilities),
            ]
            .into_boxed_slice(),
        );
        let creating: &'static [&'static CardDef] = Box::leak(vec![dungeon].into_boxed_slice());
        let driver: &'static CardDef = Box::leak(Box::new(
            vellum_card::definition::card("Sourceless Test Venture", faces).creating(creating),
        ));

        coverage::start();
        for path in dungeon_paths(dungeon) {
            let mut harness = Harness::new(driver, &[dungeon], &[dungeon.name]);
            // Keep an instant in hand so P0 retains priority in PrecombatMain between ventures.
            harness.give(Seat::P0, INSTANT.name, Zone::Hand);
            rederive(&mut harness.state, &harness.table).expect("rederive hand");
            // First venture enters room 0; each subsequent venture advances to path[step].
            for (step, &room_ix) in path.iter().enumerate() {
                let planned = (step > 0).then_some(room_ix);
                harness.cast_and_resolve(Seat::P0, driver.name, planned);
            }
            // State-based actions complete the dungeon on the next priority check (CR 704.5t).
            let _ = harness.decide();
            harness.check("dungeon completed");
            assert_eq!(
                harness.state.dungeon_place(Seat::P0).dungeon(),
                0,
                "{}: dungeon should complete at the end of {path:?}",
                dungeon.name
            );
            assert_eq!(
                harness.state.dungeon_place(Seat::P0).completed(),
                1,
                "{}: completed count at the end of {path:?}",
                dungeon.name
            );
            let number = harness.table.dungeon_named(dungeon.name).unwrap();
            assert!(
                harness.state.dungeon_place(Seat::P0).has_completed(number),
                "{}: named dungeon should be completed at the end of {path:?}",
                dungeon.name
            );
        }
        let hits = coverage::take();

        for (i, ability) in dungeon.front().abilities.iter().enumerate() {
            assert!(
                hits.contains(&address(ability)),
                "{}: room ability {i} was not exercised",
                dungeon.name
            );
        }
    }
}

/// The permanents `emblem` needs beside it: a rule it changes "as long as" something holds is
/// exercised only while that does.
fn needed_by(emblem: &CardDef) -> &'static [&'static CardDef] {
    static NEEDED: [&CardDef; 1] = [&PLANESWALKER];
    let conditional = (emblem.front().abilities.iter())
        .any(|ability| ability.rule().is_some() && ability.condition().is_some());
    if conditional { &NEEDED } else { &[] }
}

#[test]
fn every_emblem_ability_resolves() {
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    // Each emblem with the tokens and emblems its card creates, among them any the emblem does.
    let mut emblems: Vec<(&'static CardDef, &'static [&'static CardDef])> = Vec::new();
    for &card in CARDS.cards() {
        card.emblems(&mut |emblem| {
            if seen.insert(std::ptr::from_ref(emblem) as usize) {
                emblems.push((emblem, card.tokens));
            }
        });
    }
    assert!(
        !emblems.is_empty(),
        "CARDS should contain at least one emblem"
    );

    for (emblem, creating) in emblems {
        let effect: &'static vellum_card::Effect = Box::leak(Box::new(get_emblem(you(), emblem)));
        let abilities: &'static [Ability] =
            Box::leak(vec![Ability::spell().effect(effect)].into_boxed_slice());
        let faces: &'static [Face] = Box::leak(
            vec![
                Face::EMPTY
                    .cost(vellum_card::ManaCost::NONE)
                    .types(Types::SORCERY)
                    .abilities(abilities),
            ]
            .into_boxed_slice(),
        );
        let driver: &'static CardDef = Box::leak(Box::new(
            vellum_card::definition::card("Sourceless Test Emblem", faces).creating(creating),
        ));

        let extra = needed_by(emblem);
        coverage::start();
        let mut harness = Harness::new(driver, extra, &[]);
        // Give P0 extra cards in hand so cleanup exercises NO_MAXIMUM_HAND_SIZE rule changes.
        for _ in 0..4 {
            harness.give(Seat::P0, BASIC_LAND.name, Zone::Hand);
        }
        rederive(&mut harness.state, &harness.table).expect("rederive hand");
        harness.cast_and_resolve(Seat::P0, driver.name, None);
        assert_eq!(harness.state.player(Seat::P0).emblems().len(), 1);
        harness.cast_each(extra);
        // An emblem that watches "your Ring-bearer" needs one: P0's creature is it.
        let bearer = harness
            .state
            .permanents()
            .slots()
            .filter(|slot| {
                harness.state.controller(slot) == Seat::P0
                    && harness.state.definition_name(&harness.table, slot) == CREATURE.name
            })
            .sole()
            .expect("P0 controls the seeded creature");
        harness
            .state
            .set_ring_bearer(Seat::P0, bearer)
            .expect("the memo store has room for a Ring-bearer");
        rederive(&mut harness.state, &harness.table).expect("rederive Ring-bearer");

        // Compute the derived view to exercise emblem static abilities (layers).
        let _ = view(&harness.state, &harness.table, &mut harness.scratch);
        harness.check("emblem view");

        // Cast a spell to exercise cast triggers.
        harness.cast_and_resolve(Seat::P0, INSTANT.name, None);
        // And an artifact, which enters and taps.
        harness.cast_and_resolve(Seat::P0, ARTIFACT.name, None);
        let artifact = harness
            .state
            .permanents()
            .slots()
            .filter(|slot| {
                harness.state.controller(slot) == Seat::P0
                    && harness.state.definition_name(&harness.table, slot) == ARTIFACT.name
            })
            .sole()
            .expect("P0 controls the cast artifact");
        harness.activate_and_resolve(artifact, 0, ARTIFACT.name);
        // And a land, which enters.
        harness.play_land_and_resolve();
        // And a creature, which enters.
        harness.cast_and_resolve(Seat::P0, CREATURE.name, None);
        // And each activated ability of the emblem, which the artifact may pay for.
        let source = (harness.state.emblem_object(Seat::P0, 0)).expect("P0 has the emblem");
        for i in 0..emblem.front().abilities.len() {
            if emblem.front().abilities[i].kind() == AbilityKind::Activated {
                harness.activate_and_resolve(source.slot, i, emblem.name);
            }
        }

        // Run through P0's combat, end step, cleanup, P1's turn (with P1 casting a spell for
        // opponent-cast triggers, and combat damage to P0), and P0's next upkeep/draw/main
        // (exercising draw, step, and combat triggers). An emblem may end the game (e.g. a
        // combat-damage loss trigger), in which case stop advancing and verify coverage.
        if harness.advance_to(Seat::P1, TurnStep::PrecombatMain, Some(Seat::P0)) {
            harness.try_cast_and_resolve(Seat::P1, INSTANT.name);
            if harness.advance_to(Seat::P0, TurnStep::PrecombatMain, Some(Seat::P1))
                && harness.advance_to(Seat::P1, TurnStep::PrecombatMain, None)
                && harness.advance_to(Seat::P0, TurnStep::PrecombatMain, None)
            {
                // Once more with P0 attacking into a blocker, for "becomes blocked" triggers. P1
                // spent its creature attacking, so it first takes a turn that attacks with
                // nothing, to untap.
                harness.blocking = true;
                harness.advance_to(Seat::P1, TurnStep::PrecombatMain, Some(Seat::P0));
                harness.blocking = false;
            }
        }
        let hits = coverage::take();

        for (f, face) in emblem.faces.iter().enumerate() {
            for (i, ability) in face.abilities.iter().enumerate() {
                assert!(
                    hits.contains(&address(ability)),
                    "{}: face {f} ability {i} ({:?}) was not exercised by sourceless.rs",
                    emblem.name,
                    ability.kind()
                );
            }
        }
    }
}

#[test]
fn every_designation_ability_resolves_without_a_source() {
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    let mut designations: Vec<(PlayerDesignation, &'static CardDef)> = Vec::new();
    for &card in CARDS.cards() {
        for &token in card.tokens {
            if let Shape::Designation(designation) = token.shape
                && seen.insert(std::ptr::from_ref(token) as usize)
            {
                designations.push((designation, token));
            }
        }
    }
    assert!(
        !designations.is_empty(),
        "CARDS should contain at least one player designation"
    );

    let undercity = CARDS
        .cards()
        .iter()
        .copied()
        .find(|def| {
            def.front()
                .subtypes
                .read(&Words::default())
                .contains(Subtype::Undercity)
        })
        .expect("Undercity is in CARDS");

    for (designation, def) in designations {
        if def.faces.iter().all(|face| face.abilities.is_empty()) {
            continue;
        }
        let (effect, creating, sideboard): (
            vellum_card::Effect,
            Vec<&'static CardDef>,
            Vec<&'static str>,
        ) = match designation {
            PlayerDesignation::CitysBlessing | PlayerDesignation::EnduringStory => {
                unreachable!("no sourceless abilities")
            }
            PlayerDesignation::Monarch => (become_monarch(you()), vec![def], vec![]),
            PlayerDesignation::Initiative => (
                take_initiative(you()),
                vec![def, undercity],
                vec![undercity.name],
            ),
        };
        let effect: &'static vellum_card::Effect = Box::leak(Box::new(effect));
        let abilities: &'static [Ability] =
            Box::leak(vec![Ability::spell().effect(effect)].into_boxed_slice());
        let faces: &'static [Face] = Box::leak(
            vec![
                Face::EMPTY
                    .cost(vellum_card::ManaCost::NONE)
                    .types(Types::SORCERY)
                    .abilities(abilities),
            ]
            .into_boxed_slice(),
        );
        let creating: &'static [&'static CardDef] = Box::leak(creating.into_boxed_slice());
        let driver: &'static CardDef = Box::leak(Box::new(
            vellum_card::definition::card("Sourceless Test Designation", faces).creating(creating),
        ));

        let extra: Vec<&'static CardDef> = match designation {
            PlayerDesignation::CitysBlessing | PlayerDesignation::EnduringStory => {
                unreachable!("no sourceless abilities")
            }
            PlayerDesignation::Monarch => vec![],
            PlayerDesignation::Initiative => vec![undercity],
        };
        coverage::start();
        let mut harness = Harness::new(driver, &extra, &sideboard);
        harness.cast_and_resolve(Seat::P0, driver.name, None);
        // Advance through P0's end step, P1's turn (P1 attacks P0 to steal the designation),
        // and P0's next precombat main (passing through upkeep).
        harness.advance_to(Seat::P1, TurnStep::PrecombatMain, None);
        harness.advance_to(Seat::P0, TurnStep::PrecombatMain, Some(Seat::P1));
        // Advance one more turn so P1 (who now holds the designation) also hits their upkeep.
        harness.advance_to(Seat::P1, TurnStep::PrecombatMain, None);
        let hits = coverage::take();

        for (f, face) in def.faces.iter().enumerate() {
            for (i, ability) in face.abilities.iter().enumerate() {
                assert!(
                    hits.contains(&address(ability)),
                    "{}: face {f} ability {i} ({:?}) was not exercised by sourceless.rs",
                    def.name,
                    ability.kind()
                );
            }
        }
    }
}
