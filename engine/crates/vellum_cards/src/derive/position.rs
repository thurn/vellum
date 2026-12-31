//! The positions generated scenarios start from: basic lands, the designated props and the
//! card, which the position holds only where the card starts.

use vellum_card::{Amount, CostAction, CostPart, Filter, ManaCost, Measure, Node, Replaced};
use vellum_engine::card::{
    Ability, AbilityKind, Behavior, CardDef, Cost, Effect, Face, FaceIx, Keywords, Objects,
    Players, Rewrite, TargetKind, TriggerEvent, Types,
};
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, PlayerSetup, Scenario};

use super::PREFIX;
use super::play::Stimulus;
use super::witness::Witness;
use crate::{names, props, scenario_names};

use funds::{colorless_symbols, starting_lands};

pub(super) mod apart;
mod funds;
pub(super) mod partners;
pub(super) mod targets;

pub(super) use funds::distinguish_lands;
pub(crate) use partners::{matches, printed};

/// The distinct filters on a card, keeping each conjunction and alternative intact.
pub(crate) fn whole_filters(def: &CardDef) -> Vec<Filter> {
    let mut filters = Vec::new();
    let mut children = 0;
    def.filters(&mut |filter| {
        if children > 0 {
            children -= 1;
            return;
        }
        // Both walks visit every part after its parent. Keep the whole filter
        // so a card outside a bound can still meet the surrounding constraints.
        filter.walk(&mut |node| children += usize::from(matches!(node, Node::Filter(_))));
        children -= 1;
        if *filter != Filter::Any && !filters.contains(filter) {
            filters.push(*filter);
        }
    });
    filters
}

/// The mana sources for a card in a paired scenario, including any colorless costs.
pub(crate) fn lands_for(def: &'static CardDef, face: FaceIx, in_hand: bool) -> Vec<&'static str> {
    let place = if in_hand {
        Place::Hand
    } else {
        Place::Battlefield(face)
    };
    let mut lands = starting_lands(def, place);
    // The starting lands cover colored symbols and snow. A hybrid symbol
    // may need another land of one of its two colors.
    let hybrid = def.face(face).cost.hybrid;
    if in_hand && !hybrid.is_empty() {
        let price = ManaCost {
            hybrid,
            ..ManaCost::NONE
        };
        if let Some(extra) = super::recipe::lands_for_mana_spent(price, ManaCost::NONE) {
            lands.extend(extra.into_iter().map(|p| p.card));
        }
    }
    lands.extend(std::iter::repeat_n(
        names::STRIP_MINE,
        colorless_symbols(def, place),
    ));
    lands
}

/// The turn a scenario's main phase is in, player 0 active.
pub(super) const TURN: u16 = 3;

/// The last turn a run plays into: the opponent's, where its "each opponent's" steps are.
pub(super) const LAST_TURN: u16 = TURN + 1;

/// Player 0's starting lands. [`more_lands`] adds any the card's costs still need.
const LANDS: &[&str] = &[
    names::PLAINS,
    names::PLAINS,
    names::PLAINS,
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::SWAMP,
    names::SWAMP,
    names::MOUNTAIN,
    names::MOUNTAIN,
];

/// Player 0's other cards in hand: a land to discard, a sorcery to cast, which a "whenever
/// you cast" ability waits for and a counterspell answers, a creature spell for a response
/// that wants one, and a blue card to exile for an evoke.
const HAND: &[&str] = &[names::PLAINS, props::SORCERY.card, props::VANILLA.card];

/// The opponent's permanents: one of each kind a target or a sacrifice may want, among them a
/// tapped creature of mana value 2. No planeswalker: neither oracle's exporter can say which
/// a creature put onto the battlefield attacking attacks.
pub(super) const OPPONENT_PERMANENTS: &[Permanent] = &[
    Permanent::new(props::FLIER.card),
    Permanent::new(props::VANILLA.card).tapped(),
    Permanent::new(props::ARTIFACT.card),
    Permanent::new(props::NONBASIC_LAND.card),
    Permanent::new(names::ISLAND),
    Permanent::new(names::ISLAND),
];

/// The opponent's hand: a look at it, or a discard from it, finds a choice.
const OPPONENT_HAND: &[&str] = &[props::INSTANT.card, props::REMOVAL.card, names::ISLAND];

/// Each library, top first: lands and spells for a draw, a dig or a search to find, and few
/// enough that drawing seven, as an ultimate may, finds it empty. Two cards of distinct names
/// pass a search for a land, and two a search for an instant or sorcery of mana value 2 or
/// less, so that such a search for one card and the same search for two end differently: the
/// search for two asks again, with the first card it found still in the library.
const LIBRARY: &[&str] = &[
    names::ISLAND,
    props::ARTIFACT.card,
    names::PLAINS,
    props::FLIER.card,
    props::INSTANT.card,
    props::SORCERY.card,
];

/// Pad `library` when a fixed-count library effect or an offspring enters-dig needs more
/// cards than `LIBRARY` holds, and use one card name when an effect always shuffles so each
/// oracle sees the same top cards.
fn library_for(def: &CardDef, library: &'static [&'static str]) -> &'static [&'static str] {
    let needed = super::witness::library::needed_library_len(def, library.len());
    // A shuffle that always happens leaves chance which card is on top, and each oracle
    // shuffles its own way, so a scenario that then looks at the top card would end
    // differently in each. A library of one name gives every shuffle the same result.
    if def.faces.iter().any(|face| {
        face.abilities.iter().any(
            |ability| matches!(ability.body(), Behavior::Data(effect) if always_shuffles(effect)),
        )
    }) {
        return leak(vec![names::ISLAND; needed]);
    }
    if needed == library.len() {
        return library;
    }
    let mut padded = library.to_vec();
    let filler = if library.is_empty() {
        &[names::ISLAND][..]
    } else {
        library
    };
    while padded.len() < needed {
        padded.push(filler[padded.len() % filler.len()]);
    }
    leak(padded)
}

/// Whether the effect shuffles a library every time it resolves, as opposed to a shuffle that a
/// player may choose or that a condition decides.
pub(super) fn always_shuffles(effect: &Effect) -> bool {
    match effect {
        Effect::Shuffle { .. } => true,
        Effect::Sequence(effects) => effects.iter().any(always_shuffles),
        _ => false,
    }
}

/// The basic lands a mana source of the card's pays beside, one at a time: whichever its
/// owner taps, the card pays the rest.
const BESIDE: [&str; 2] = [names::ISLAND, names::PLAINS];

/// Where a scenario's card starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    Hand,
    /// On the battlefield with this face up.
    Battlefield(FaceIx),
    Graveyard,
    Exile,
    /// On the battlefield with this face up, a mana ability's, beside this basic land, the
    /// only other mana its owner has.
    Mana(FaceIx, &'static str),
}

impl Place {
    /// The places a scenario of `def` starts from.
    pub(super) fn of(def: &'static CardDef) -> Vec<Place> {
        let mut places = vec![Place::Hand];
        if is_permanent(def.front()) {
            places.push(Place::Battlefield(FaceIx::FRONT));
        }
        // A modal double-faced card has its back face up when its own ability transforms it.
        let transforms = || {
            let turns = |e: &Effect| matches!(*e, Effect::Transform(Objects::This));
            (def.front().abilities.iter())
                .flat_map(super::instructions)
                .any(|(effect, _)| effect.any(&turns))
        };
        if matches!(
            def.shape,
            vellum_card::definition::Shape::Transforming | vellum_card::definition::Shape::Flip
        ) || def.shape == vellum_card::definition::Shape::Modal && transforms()
        {
            places.push(Place::Battlefield(FaceIx::BACK));
        }
        if def.shape == vellum_card::definition::Shape::Room {
            places.extend([FaceIx::BACK, FaceIx::LOCKED].map(Place::Battlefield));
        }
        places.push(Place::Graveyard);
        if def
            .faces
            .iter()
            .flat_map(|face| face.abilities)
            .any(|a| !a.zones().contains(Zone::Battlefield) && a.zones().contains(Zone::Exile))
            || def
                .faces
                .iter()
                .flat_map(|face| face.casting)
                .any(|option| matches!(option, vellum_card::CastingOption::FromExile))
        {
            places.push(Place::Exile);
        }
        for (f, face) in def.faces.iter().enumerate() {
            let makes_mana = face.abilities.iter().any(|a| a.kind() == AbilityKind::Mana);
            if makes_mana && is_permanent(face) {
                let face = if f == 0 { FaceIx::FRONT } else { FaceIx::BACK };
                places.extend(BESIDE.map(|land| Place::Mana(face, land)));
            }
        }
        places
    }

    pub(super) fn words(self) -> String {
        let face = |face: FaceIx| match face {
            FaceIx::FRONT => "",
            FaceIx::LOCKED => " with both doors locked",
            _ => " transformed",
        };
        match self {
            Place::Hand => "from hand".to_owned(),
            Place::Battlefield(f) => format!("on the battlefield{}", face(f)),
            Place::Graveyard => "from the graveyard".to_owned(),
            Place::Exile => "from exile".to_owned(),
            Place::Mana(f, land) => format!("paying beside {land}{}", face(f)),
        }
    }
}

fn is_permanent(face: &Face) -> bool {
    face.types.intersects(
        Types::ARTIFACT
            .union(Types::BATTLE)
            .union(Types::CREATURE)
            .union(Types::ENCHANTMENT)
            .union(Types::LAND)
            .union(Types::PLANESWALKER),
    )
}

/// `names` without the card `except`.
fn without(names: &[&'static str], except: &str) -> Vec<&'static str> {
    names.iter().copied().filter(|&n| n != except).collect()
}

fn leak<T>(v: Vec<T>) -> &'static [T] {
    Vec::leak(v)
}

/// Whether a face has an ability that triggers before its controller's precombat main phase
/// begins, in their own turn: a scenario that starts there with the card on the battlefield
/// would skip it, where the oracles play turn 3's beginning phase first.
fn triggers_before_main(face: &Face) -> bool {
    face.abilities.iter().any(|a| {
        a.trigger().is_some_and(|trigger| {
            !trigger.delayed
                && !matches!(trigger.whose, Players::EachOpponent)
                && match trigger.event {
                    TriggerEvent::Step(step) | TriggerEvent::FirstStep(step) => {
                        (step as u8) < TurnStep::PrecombatMain as u8
                    }
                    TriggerEvent::MainPhase => true,
                    _ => false,
                }
        })
    })
}

/// Whether the card starts on the battlefield in `place` with an ability that triggers before
/// the main phase, so that its scenarios play the beginning phase first.
pub(super) fn early(def: &'static CardDef, place: Place) -> bool {
    match place {
        Place::Battlefield(f) | Place::Mana(f, _) => triggers_before_main(def.face(f)),
        Place::Hand | Place::Graveyard | Place::Exile => false,
    }
}

/// The card as a permanent with face `f` up: a planeswalker with the loyalty its costliest
/// ability takes, a permanent that enters with counters with those, one whose ability
/// removes a counter with one of that kind, and one whose ability untaps it tapped.
pub(crate) fn permanent(def: &'static CardDef, f: FaceIx) -> Permanent {
    let face = def.face(f);
    let mut permanent = Permanent::new(def.name);
    if f != FaceIx::FRONT {
        permanent = permanent.transformed();
    }
    let costs = || face.abilities.iter().map(Ability::cost);
    let most = costs()
        .filter_map(Cost::loyalty_change)
        .map(|change| -i16::from(change))
        .max();
    if let (Some(most), Some(printed)) = (most, face.loyalty)
        && most > i16::from(printed)
    {
        permanent = permanent.counters(CounterKind::Loyalty, most as u8);
    }
    // The counters it enters with, as a permanent that entered has them ("enters with ten
    // ice counters on it"). One cast for X is placed as if X were 1, so that a 0/0 that
    // enters with X +1/+1 counters starts on the battlefield alive.
    let enters_with = (face.abilities.iter())
        .filter_map(Ability::replacement)
        .filter(|r| r.replaces != Replaced::ThisTurnedFaceUp)
        .find_map(|r| match r.rewrite {
            Rewrite::EntersWithCounters(kind, &Amount::Fixed(n)) => Some((kind, n)),
            Rewrite::EntersWithCounters(kind, _) => Some((kind, 1)),
            // One that starts on the battlefield rolled nothing, so its base size is 0/0.
            Rewrite::EnterWithRolledCounters(_) | Rewrite::EnterWithRolledBasePt { .. } => {
                Some((CounterKind::PlusOne, 1))
            }
            // Sunburst's counters, as a spell cast with two colors of mana puts them on.
            Rewrite::Sunburst if face.types.contains(Types::CREATURE) => {
                Some((CounterKind::PlusOne, 2))
            }
            Rewrite::Sunburst => Some((CounterKind::Charge, 2)),
            _ => None,
        });
    if let Some((kind, n)) = enters_with {
        permanent = permanent.counters(kind, n);
    } else if let Some((kind, n)) = costs().find_map(Cost::removes) {
        // Counters of any kind: +1/+1 counters, which any creature can hold.
        permanent = permanent.counters(kind.unwrap_or(CounterKind::PlusOne), n);
    } else if let Some(kind) = partners::own_counter(face) {
        permanent = permanent.counters(kind, 1);
    }
    // An ability with {Q} can be activated only while its permanent is tapped (see CR 107.6),
    // so a permanent with one starts tapped, as one that attacked would be.
    if costs().any(Cost::untaps) {
        permanent = permanent.tapped();
    }
    permanent
}

/// `library` with the cards `witness` puts on top of it.
fn with_witness_library(
    library: &'static [&'static str],
    witness: Option<&Witness>,
) -> &'static [&'static str] {
    match witness {
        Some(witness) if !witness.mine_library.is_empty() => {
            leak([witness.mine_library, library].concat())
        }
        _ => library,
    }
}

/// The position a scenario of `def` starting in `place` begins from, before any action, with
/// what `witness` adds.
pub(super) fn start(def: &'static CardDef, place: Place, witness: Option<&Witness>) -> Scenario {
    let card = def.name;
    let mut battlefield: Vec<Permanent> = starting_lands(def, place)
        .into_iter()
        .map(Permanent::new)
        .collect();
    let mut hand = without(HAND, card);
    let mut opponent_hand = without(OPPONENT_HAND, card);
    let mut opponent_added: &[Permanent] = &[];
    let mut opponent_graveyard = without(&[props::SORCERY.card], card);
    let mut graveyard = without(&[props::INSTANT.card], card);
    if let Some(witness) = witness {
        opponent_graveyard.splice(0..0, witness.theirs_graveyard.iter().copied());
        graveyard.splice(0..0, witness.mine_graveyard.iter().copied());
        battlefield.extend_from_slice(witness.mine);
        hand.extend_from_slice(witness.hand);
        opponent_hand.extend(witness.opponent_hand());
        opponent_added = witness.theirs;
    }
    let mut exile: Vec<&'static str> = partners::exiled_targets(def);
    match place {
        Place::Hand => hand.insert(0, card),
        Place::Battlefield(f) | Place::Mana(f, _) => battlefield.push(permanent(def, f)),
        Place::Graveyard => graveyard.insert(0, card),
        Place::Exile => exile.insert(0, def.name),
    }
    if !matches!(place, Place::Mana(..)) {
        battlefield.extend(std::iter::repeat_n(
            Permanent::new(names::STRIP_MINE),
            colorless_symbols(def, place),
        ));
    }
    if matches!(place, Place::Hand | Place::Graveyard | Place::Exile) {
        partners::add_return_costs(def, &mut battlefield);
        partners::add_counted_sacrifices(def, &mut battlefield);
        partners::add_counted_taps(def, &mut battlefield);
        // See CR 205.4e: only a player with a legendary creature or planeswalker may cast it.
        if def.front().is_legendary_spell() {
            battlefield.push(Permanent::new(props::PLANESWALKER.card));
        }
        battlefield.extend(
            funds::restricted_mana_sources(def)
                .into_iter()
                .map(Permanent::new),
        );
    }
    battlefield.extend(apart::candidates(def, place));
    let library = leak(without(LIBRARY, card));
    let sized = library_for(def, library);
    let own_library = with_witness_library(sized, witness);
    let opponent_library = if sized.len() > library.len() {
        sized
    } else {
        library
    };
    let early = early(def, place);
    let opponent = opponent_permanents(card, opponent_added, early);
    let at = if early {
        (TURN - 1, P1, TurnStep::PostcombatMain)
    } else {
        (TURN, P0, TurnStep::PrecombatMain)
    };
    let witness_cards = witness.iter().flat_map(|w| w.cards());
    let resources = battlefield.iter().map(|p| p.card);
    let interactions = interaction_cards(
        witness_cards
            .chain(resources)
            .chain(exile.iter().copied())
            .filter(|&name| name != card),
    );
    let mut scenario = Scenario::new(PREFIX)
        .at(at.0, at.1, at.2)
        .interaction(leak(interactions));
    let life = witness.and_then(super::witness::life_of);
    scenario.setup.players[0] = PlayerSetup {
        life: life.unwrap_or(PlayerSetup::NEW.life),
        hand: leak(hand),
        permanents: leak(battlefield),
        graveyard: leak(graveyard),
        exile: leak(exile),
        library: own_library,
        ..PlayerSetup::NEW
    };
    scenario.setup.players[1] = PlayerSetup {
        hand: leak(opponent_hand),
        permanents: leak(opponent),
        graveyard: leak(opponent_graveyard),
        ante: opponent_ante(def),
        library: opponent_library,
        ..PlayerSetup::NEW
    };
    scenario
}

/// The opponent's permanents other than `card`, with those a witness `added`. `XMage` untaps the
/// permanents of the player active as a scenario starts, so in the opponent's turn, when the
/// scenario starts `early`, theirs start untapped.
fn opponent_permanents(card: &str, added: &[Permanent], early: bool) -> Vec<Permanent> {
    OPPONENT_PERMANENTS
        .iter()
        .chain(added)
        .filter(|p| p.card != card)
        .map(|&p| Permanent {
            tapped: p.tapped && !early,
            ..p
        })
        .collect()
}

fn opponent_ante(def: &'static CardDef) -> &'static [&'static str] {
    let targets_ante = def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter())
        .any(|ability| {
            ability
                .targets()
                .iter()
                .any(|target| target.kind == TargetKind::AnteCard)
        });
    if targets_ante {
        leak(without(&[props::VANILLA.card], def.name))
    } else {
        &[]
    }
}

/// Play the original openings as well as this board. Adding legal targets can
/// hide the case where a spell or ability has no legal target.
pub(in crate::derive) fn with_filter_partners(
    def: &'static CardDef,
    place: Place,
    start: &Scenario,
) -> Option<Scenario> {
    if matches!(place, Place::Mana(..)) {
        return None;
    }
    let players = &start.setup.players;
    let mut battlefield = [
        players[0].permanents.to_vec(),
        players[1].permanents.to_vec(),
    ];
    let before = battlefield.each_ref().map(Vec::len);
    if !partners::add(def, &mut battlefield, early(def, place)) {
        return None;
    }

    let [mine, theirs] = battlefield;
    let added = mine[before[0]..]
        .iter()
        .chain(&theirs[before[1]..])
        .map(|permanent| permanent.card);
    let other = interaction_cards(start.interaction.iter().copied().chain(added));
    let mut scenario = (*start).interaction(leak(other));
    scenario.setup.players[0].permanents = leak(mine);
    scenario.setup.players[1].permanents = leak(theirs);
    Some(scenario)
}

/// The position with a face-down creature of player 0's beside a card that triggers when a
/// permanent other than itself is turned face up, so a scenario can turn that creature face up
/// (CR 701.40a): a manifested creature card "can be turned face up for its mana cost".
pub(super) fn with_face_down_partner(
    def: &CardDef,
    place: Place,
    start: &Scenario,
) -> Option<Scenario> {
    let listens = def
        .faces
        .iter()
        .flat_map(|face| face.abilities)
        .filter_map(Ability::trigger)
        .any(|t| {
            t.event == TriggerEvent::TurnedFaceUp
                && !matches!(t.subject, vellum_card::Subject::This)
        });
    if !listens || !matches!(place, Place::Battlefield(_)) {
        return None;
    }
    let mut scenario = *start;
    let mut mine = scenario.setup.players[0].permanents.to_vec();
    mine.push(Permanent::new(props::VANILLA.card).manifested());
    scenario.setup.players[0].permanents = leak(mine);
    Some(scenario)
}

/// Keep the ordinary position and also try one with enough cards for fixed exile costs.
/// Distinct names let the runner identify a payment even when it has to ask which card to exile.
pub(super) fn with_graveyard_payment(
    def: &CardDef,
    place: Place,
    start: &Scenario,
) -> Option<Scenario> {
    let costs: Vec<_> = match place {
        Place::Hand => def.faces.iter().map(|face| face.additional_cost).collect(),
        Place::Graveyard => def
            .faces
            .iter()
            .flat_map(|face| face.casting)
            .filter(|option| option.from_graveyard())
            .map(|option| option.parts())
            .collect(),
        Place::Battlefield(face) => def
            .face(face)
            .abilities
            .iter()
            .filter(|ability| ability.zones().contains(Zone::Battlefield))
            .map(|ability| ability.cost().parts())
            .collect(),
        Place::Exile | Place::Mana(..) => return None,
    };
    let setup = start.setup.players[P0.index()];
    let mut graveyard = setup.graveyard.to_vec();
    for parts in costs {
        // Cards spent on one part cannot pay a later part of the same cost.
        let mut available = graveyard.clone();
        for part in parts {
            // Craft's materials may be graveyard cards too (see CR 702.167b).
            let (CostPart::Chosen(CostAction::Exile, chosen) | CostPart::Materials(chosen)) = part
            else {
                continue;
            };
            if chosen.zone != Zone::Graveyard {
                continue;
            }
            // One card for each kind ([`Measure::EachOf`]), or several of one kind.
            let (each, one) = match chosen.measure {
                Measure::EachOf(kinds) => (kinds, 1),
                Measure::Count(n) => (std::slice::from_ref(&chosen.filter), n),
                _ => continue,
            };
            for &filter in each {
                let mut needed = one;
                let eligible = |name: &str| {
                    name != def.name
                        && crate::CARDS.get(name).is_some_and(|card| {
                            partners::matches(filter, P0, &|filter| {
                                printed(
                                    filter,
                                    Permanent::new(card.name),
                                    card.front(),
                                    Zone::Graveyard,
                                )
                            }) == Some(true)
                        })
                };
                available.retain(|name| {
                    if needed > 0 && eligible(name) {
                        needed -= 1;
                        false
                    } else {
                        true
                    }
                });
                let candidates = props::ALL
                    .iter()
                    .map(|prop| prop.card)
                    .chain(LANDS.iter().copied())
                    .chain(crate::derive::partner_cards().iter().map(|card| card.name));
                let mut added = 0;
                for name in candidates {
                    if added == needed {
                        break;
                    }
                    if !graveyard.contains(&name) && eligible(name) {
                        graveyard.push(name);
                        added += 1;
                    }
                }
            }
        }
    }
    let added = &graveyard[setup.graveyard.len()..];
    if added.is_empty() {
        return None;
    }
    let interactions = interaction_cards(
        start
            .interaction
            .iter()
            .copied()
            .chain(added.iter().copied()),
    );
    let mut scenario = (*start).interaction(leak(interactions));
    scenario.setup.players[P0.index()].graveyard = leak(graveyard);
    Some(scenario)
}

/// Adds objects that can pay a spell's mana cost when mana itself is forbidden.
pub(super) fn with_object_payment(
    def: &CardDef,
    place: Place,
    start: &Scenario,
) -> Option<Scenario> {
    let face = def.front();
    let casts_here = match place {
        Place::Hand => true,
        Place::Graveyard => face
            .abilities
            .iter()
            .any(|a| a.self_cast_zone() == Some(Zone::Graveyard)),
        _ => false,
    };
    if !casts_here || !face.cant_spend_mana() {
        return None;
    }
    let mut scenario = *start;
    let setup = &mut scenario.setup.players[P0.index()];
    let mut graveyard = setup.graveyard.to_vec();
    // Start with the objects needed for the payment. XMage's automatic payer can tap
    // otherwise unused lands while setting up a no-mana payment.
    let mut permanents: Vec<_> = setup
        .permanents
        .iter()
        .copied()
        .filter(|permanent| {
            crate::CARDS.get(permanent.card).is_none_or(|card| {
                !card
                    .face(permanent.face)
                    .abilities
                    .iter()
                    .any(|a| a.kind() == AbilityKind::Mana)
            })
        })
        .collect();
    if face.keywords.contains(Keywords::DELVE) {
        graveyard.extend(std::iter::repeat_n(
            names::SWAMP,
            usize::from(face.cost.generic),
        ));
    } else if face.keywords.contains(Keywords::CONVOKE) {
        permanents.extend(std::iter::repeat_n(
            Permanent::new(props::COLORLESS_CREATURE.card),
            usize::from(face.cost.generic),
        ));
    }
    if face.keywords.contains(Keywords::CONVOKE) {
        let colored = (0..5).filter_map(|i| {
            let count = face.cost.symbols[i];
            (count > 0).then_some((1 << i, count))
        });
        for (colors, count) in colored.chain(face.cost.hybrid.pairs()) {
            let creature = [
                props::GREEN_CREATURE,
                props::GREEN_WHITE_CREATURE,
                props::FLIER,
            ]
            .into_iter()
            .map(|prop| prop.card)
            .filter(|&name| name != def.name)
            .find(|name| {
                crate::CARDS
                    .get(name)
                    .is_some_and(|card| card.front().colors.0 & colors != 0)
            })?;
            permanents.extend(std::iter::repeat_n(
                Permanent::new(creature),
                usize::from(count),
            ));
        }
    }
    setup.graveyard = leak(graveyard);
    setup.permanents = leak(permanents);
    Some(scenario)
}

/// Name added cards as explicit interactions, but for those any scenario may name. It asks what
/// the naming check asks, so a card complete from the store is declared when a card file makes
/// a token of its name.
fn interaction_cards(cards: impl Iterator<Item = &'static str>) -> Vec<&'static str> {
    let mut cards: Vec<_> = cards
        .filter(|card| scenario_names::is_handwritten(card) && !scenario_names::is_shared(card))
        .collect();
    cards.sort_unstable();
    cards.dedup();
    cards
}

/// What a scenario does before its opening: for a card on the battlefield with an ability
/// that triggers in its controller's beginning phase, play that phase from the turn before,
/// resolving what triggers. Passing priority, rather than advancing straight to the step, lets
/// each question such an ability asks ("you may draw two additional cards") be asked and its
/// answers explored.
pub(super) fn preamble(def: &'static CardDef, place: Place) -> Vec<Stimulus> {
    if early(def, place) {
        [TurnStep::Upkeep, TurnStep::PrecombatMain]
            .map(|step| Stimulus::PassUntil(TURN, step))
            .to_vec()
    } else {
        Vec::new()
    }
}
