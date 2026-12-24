//! Openings for a search of a library: how many cards it finds, whose library it searches and
//! which kinds of card it accepts.
//!
//! The library the other openings search holds lands of two names and few other cards, so a
//! search for one card and a search for two end the same where only one card fits, and a search
//! for "a Forest or Plains card" that lost one of the two still finds the other.

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, ChosenKind, Effect, Filter, ManaCost, Node, Players,
    StatValue, Subject, Taken, TriggerEvent, Zone,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, Pick};
use vellum_scenario_types::ME;

use super::apart::{FREE_SPELL, bare, find};
use super::has_effect;
use super::reach::{from_hand, opening_for, prepare, reach};
use super::sequences::add_mana_lands;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN, partners};
use crate::derive::recipe::{Opening, matches};
use crate::derive::witness::damage::add_permanent;
use crate::derive::witness::library::DIG_FILLER_POOL;
use crate::{CARDS, names, props};

pub(super) fn openings(def: &'static CardDef, i: usize, ability: &Ability, out: &mut Vec<Opening>) {
    out.extend(dig_for_a_chosen_type(def, i, ability));
    let Some((filter, count)) = find(ability, |e| match *e {
        Effect::Search {
            filter,
            count: Amount::Fixed(count @ 1..=3),
            ..
        } => Some((filter, usize::from(count))),
        _ => None,
    }) else {
        return;
    };
    out.extend(find_from_several(def, i, ability, filter, count));
    each_kind_alone(def, i, ability, filter, out);
}

/// The X announced for a card that searches for "mana value X or less".
const ANNOUNCED: i8 = 2;

/// `filter` with each comparison with X made one with [`ANNOUNCED`], or `None` when it has none.
fn with_announced_x(filter: Filter) -> Option<Filter> {
    match filter {
        Filter::Stat {
            stat,
            cmp,
            value: StatValue::X,
        } => Some(Filter::Stat {
            stat,
            cmp,
            value: StatValue::Number(ANNOUNCED),
        }),
        Filter::All(parts) => {
            let changed: Vec<_> = parts.iter().map(|&p| with_announced_x(p)).collect();
            changed.iter().any(Option::is_some).then(|| {
                let parts = parts.iter().zip(changed);
                Filter::All(Vec::leak(parts.map(|(&p, c)| c.unwrap_or(p)).collect()))
            })
        }
        _ => None,
    }
}

/// Cards that `filter` refuses, to put below the ones a search can find.
fn fillers(def: &CardDef, filter: Filter) -> Vec<&'static str> {
    DIG_FILLER_POOL
        .into_iter()
        .filter(|&card| {
            card != def.name
                && CARDS
                    .get(card)
                    .is_some_and(|c| !matches(filter, c, P0, Zone::Library))
        })
        .take(4)
        .collect()
}

/// Give both players the library `cards`.
fn libraries(def: &CardDef, opening: &mut Opening, cards: Vec<&'static str>) {
    for &card in &cards {
        opening.admit(def, card);
    }
    let cards: &'static [_] = Vec::leak(cards);
    for player in &mut opening.start.setup.players {
        player.library = cards;
    }
}

fn find_card(card: &'static str) -> Stimulus {
    Stimulus::Act(ME.answers(DecisionKind::ChooseUpTo, Pick::Card { card }))
}

/// Whether `ability` waits for a permanent to be turned face down as it enters, which the card
/// itself puts there.
fn waits_for_face_down(ability: &Ability) -> bool {
    ability.trigger().is_some_and(|t| {
        let mut face_down = false;
        if let (TriggerEvent::Enters, Subject::A(filter)) = (t.event, t.subject) {
            filter.walk(&mut |node| face_down |= matches!(node, Node::Filter(Filter::FaceDown)));
        }
        face_down
    })
}

/// Search with one more matching card in each library than the search can find. A search for
/// fewer finds nothing to answer with, one for more asks again, and one by the other player
/// asks them. This is for the searches the earlier openings leave out: one activated from hand
/// (typecycling), one limited by X, one for a card with a certain name (partner with), one that
/// a sacrifice pays for, and one that waits for the card to put something face down.
fn find_from_several(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    filter: Filter,
    count: usize,
) -> Option<Opening> {
    let announced = with_announced_x(filter);
    let sacrificed = find(ability, |e| match *e {
        Effect::SacrificeChosen {
            player: Players::You,
            filter,
            count: Amount::Fixed(1),
            ..
        } => Some(filter),
        _ => None,
    });
    let face_down = waits_for_face_down(ability);
    let named = matches!(filter, Filter::Named(_));
    if !(from_hand(ability) || announced.is_some() || sacrificed.is_some() || face_down || named) {
        return None;
    }
    let filter = announced.unwrap_or(filter);
    let mut found = partners::library_matches(def, filter, count + 1);
    let &first = found.first()?;
    // A library may hold several cards of one name, and "a card named" has no other.
    while found.len() <= count {
        found.push(first);
    }
    let label = format!("search for {count} of several cards");
    let mut opening = if face_down {
        // The card is cast, and its own first ability puts a card of the library face down.
        let mut opening = bare(def, Place::Hand, label);
        add_mana_lands(&mut opening, P0, def.front().cost);
        opening.cast(def, P0, def.name);
        opening
    } else {
        let mut opening = opening_for(def, ability, label);
        if !prepare(def, ability, &mut opening) || !reach(def, i, ability, &mut opening) {
            return None;
        }
        opening
    };
    if announced.is_some() {
        let more = ManaCost {
            generic: ANNOUNCED.unsigned_abs(),
            ..ManaCost::NONE
        };
        add_mana_lands(&mut opening, P0, more);
        opening
            .stimuli
            .push(Stimulus::Aim(ME.x(ANNOUNCED.unsigned_abs())));
    }
    if let Some(sacrificed) = sacrificed {
        let (_, first) = partners::candidate(def, sacrificed, &|_| false)?;
        let (_, second) = partners::candidate(def, sacrificed, &|name| name == first.card)?;
        for permanent in [first, second] {
            add_permanent(&mut opening, def, P0, permanent);
        }
    }
    let mut library = Vec::new();
    if face_down {
        library.extend([props::ARTIFACT.card, props::FLIER.card]);
    }
    library.extend(&found);
    library.extend(fillers(def, filter));
    libraries(def, &mut opening, library);
    opening
        .stimuli
        .extend(found.iter().take(count).map(|&card| find_card(card)));
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

/// Search a library where only one of the kinds the filter names is there, once for each kind.
/// A filter without that kind, or with another in its place, finds nothing.
fn each_kind_alone(
    def: &'static CardDef,
    i: usize,
    ability: &Ability,
    filter: Filter,
    out: &mut Vec<Opening>,
) {
    if ability.kind() == AbilityKind::Static
        || has_effect(ability, &|e| {
            matches!(e, Effect::SacrificeChosen { .. } | Effect::Dig { .. })
        })
    {
        return;
    }
    for (kind, only) in partners::exclusive_subjects(filter).enumerate() {
        let Some(&card) = partners::library_matches(def, only, 1).first() else {
            continue;
        };
        let label = format!("search a library with only kind {kind} to find");
        let mut opening = opening_for(def, ability, label);
        if !prepare(def, ability, &mut opening) || !reach(def, i, ability, &mut opening) {
            return;
        }
        let mut library = vec![card];
        library.extend(fillers(def, filter));
        libraries(def, &mut opening, library);
        opening.stimuli.extend([find_card(card), Stimulus::Keep]);
        out.push(opening);
    }
}

/// Look for a creature of the type chosen as the source entered, where only the last card
/// looked at is one, and draw and cast the card below it next turn, as
/// `apart::dig_to_the_last_card` does. A source that starts on the battlefield has no type
/// chosen, so nothing it looks at fits. It is activated in the opponent's turn, when "each
/// player" would have the opponent look first.
fn dig_for_a_chosen_type(def: &'static CardDef, i: usize, ability: &Ability) -> Option<Opening> {
    let look = find(ability, |e| match *e {
        Effect::Dig {
            look: Amount::Fixed(look @ 2..=6),
            take: Taken::Choose(choose),
            ..
        } => {
            let mut chosen = false;
            choose.filter.walk(&mut |node| {
                chosen |= matches!(node, Node::Filter(Filter::Chosen(ChosenKind::CreatureType)));
            });
            chosen.then_some(usize::from(look))
        }
        _ => None,
    })?;
    let index = u8::try_from(i).ok()?;
    if ability.kind() != AbilityKind::Activated || def.name == FREE_SPELL {
        return None;
    }
    let mut opening = bare(def, Place::Hand, "dig for a creature of the chosen type");
    let creature = props::GREEN_CREATURE.card;
    opening.permanent(P0, creature);
    add_mana_lands(&mut opening, P0, def.front().cost);
    add_mana_lands(&mut opening, P0, ability.cost().mana);
    let mut library: Vec<_> = [names::PLAINS, names::ISLAND, names::SWAMP]
        .into_iter()
        .cycle()
        .take(look + 4)
        .collect();
    library[look - 1] = creature;
    library[look] = FREE_SPELL;
    libraries(def, &mut opening, library);
    opening.cast(def, P0, def.name);
    opening.stimuli.extend([
        Stimulus::Aim(ME.answers(DecisionKind::ChooseObject, Pick::Named { name: "Bear" })),
        Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
        Stimulus::PassPriorityTo(P0),
        Stimulus::Try(Action::activate(P0, def.name, index)),
        find_card(creature),
        Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain),
        Stimulus::Try(Action::cast(P0, FREE_SPELL)),
        Stimulus::Keep,
    ]);
    Some(opening)
}
