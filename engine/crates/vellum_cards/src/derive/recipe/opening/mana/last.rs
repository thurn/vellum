//! Mana abilities whose product depends on the game, spent or left in the pool after every
//! other scenario: a color chosen as the source entered, counters on the source, the life its
//! controller gained, their commander's colors, and an ability granted to tokens or to creatures
//! with a counter.

use vellum_card::{
    Ability, Amount, CardDef, Colors, CounterKind, FaceIx, Filter, Kinds, ManaColor, ManaCost,
    Modification, Node, Objects, Players, Span, Tally, Term, Types, Zone,
};
use vellum_engine::{CardTable, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::ME;

use super::{Opening, battlefield_mana, lands_for_mana_spent, spend};
use crate::derive::PREFIX;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::{names, props};

const IN_PLAY: Place = Place::Battlefield(FaceIx::FRONT);

pub(in crate::derive) fn last_mana_openings(
    cards: &CardTable,
    def: &'static CardDef,
) -> Vec<Opening> {
    let mut openings = Vec::new();
    for (i, ability) in def.front().abilities.iter().enumerate() {
        let Ok(index) = u8::try_from(i) else {
            continue;
        };
        if !battlefield_mana(ability) || !ability.cost().mana.is_zero() {
            continue;
        }
        match ability.product() {
            [
                Term {
                    kinds: Kinds::Chosen,
                    ..
                },
            ] => chosen_color(cards, def, &mut openings),
            [
                Term {
                    amount: Amount::Counters(Objects::This, kind),
                    ..
                },
            ] => openings.push(from_counters(def, index, *kind)),
            [
                Term {
                    amount: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                    ..
                },
            ] => openings.push(from_life(def, index)),
            _ => {}
        }
    }
    for (i, grant) in def.front().grants.iter().enumerate() {
        granted(cards, def, i, grant, &mut openings);
    }
    openings
}

/// Play the source, choose a color that no land of player 0's makes, and spend its mana on a
/// spell of that color in their next turn, when it has untapped and a creature may use its {T}.
fn chosen_color(cards: &CardTable, def: &'static CardDef, openings: &mut Vec<Opening>) {
    let front = def.front();
    let cost = ManaCost { x: 0, ..front.cost };
    let Some(color) = ManaColor::ALL
        .into_iter()
        .take(5)
        .filter(|&c| c != ManaColor::White)
        .find(|c| cost.symbols[c.index()] == 0)
    else {
        return;
    };
    let Some(lands) = lands_for_mana_spent(cost, ManaCost::NONE) else {
        return;
    };
    let mut out = Opening::new(
        def,
        Place::Hand,
        format!("enter choosing {color:?} and spend its mana"),
    );
    out.start.setup.players[P0.index()].hand = Vec::leak(vec![def.name]);
    out.start.setup.players[P1.index()].permanents = &[];
    out.fund(def, &lands);
    out.stimuli.extend([
        Stimulus::Try(if front.types.contains(Types::LAND) {
            ME.plays(def.name)
        } else {
            ME.casts(def.name)
        }),
        Stimulus::Aim(ME.chooses_color(Colors(1 << color.index()))),
        Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain),
    ]);
    spend(cards, def, out, color, 0, openings);
}

/// Start with two counters of the kind the ability counts, and leave its mana in the pool.
fn from_counters(def: &'static CardDef, index: u8, kind: CounterKind) -> Opening {
    let mut out = Opening::new(
        def,
        IN_PLAY,
        format!("tap ability {index} with two {} counters", kind.name()),
    );
    let mine = &mut out.start.setup.players[P0.index()];
    let mut board = mine.permanents.to_vec();
    for source in board.iter_mut().filter(|p| p.card == def.name) {
        *source = source.counters(kind, 2);
    }
    mine.permanents = Vec::leak(board);
    out.stimuli.extend([
        Stimulus::Try(Action::activate(P0, def.name, index)),
        Stimulus::Keep,
    ]);
    out
}

/// Gain two life by exiling a creature with power 2, and cast a spell with the two mana.
fn from_life(def: &'static CardDef, index: u8) -> Opening {
    let mut out = Opening::new(
        def,
        IN_PLAY,
        format!("spend the mana of ability {index} after gaining life"),
    );
    let creature = Permanent::new(props::COLORLESS_CREATURE.card).counters(CounterKind::PlusOne, 2);
    out.fund(def, &[creature, Permanent::new(names::PLAINS)]);
    out.cast(def, P0, names::SWORDS_TO_PLOWSHARES);
    out.aim(P0, creature.card);
    // An ability that makes one mana can't pay for this spell of mana value 2.
    out.cast(def, P0, props::VANILLA.card);
    out.stimuli.push(Stimulus::Announce);
    out
}

/// Spend the mana of an ability granted to tokens, or to creatures with a counter, which no
/// ordinary card in play is. The recipient is player 0's only other permanent.
fn granted(
    cards: &CardTable,
    def: &'static CardDef,
    index: usize,
    grant: &Ability,
    openings: &mut Vec<Opening>,
) {
    let affected = def.front().abilities.iter().find_map(|a| {
        let layer = a.layer()?;
        (layer.modifications.iter())
            .any(|m| matches!(m, Modification::Grant(ix) if ix.index() == index))
            .then_some(layer.affected)
    });
    let (
        Some(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }),
        Some((color, _)),
    ) = (affected, super::payment(grant, &[]))
    else {
        return;
    };
    let mut counter = None;
    let mut token = false;
    filter.walk(&mut |node| match node {
        Node::Filter(Filter::WithCounter(kind)) => {
            counter = Some(kind.unwrap_or(CounterKind::PlusOne));
        }
        Node::Filter(Filter::Token) => token = true,
        _ => {}
    });
    let mut out = Opening::new(
        def,
        IN_PLAY,
        format!("spend {color:?} mana that grant {index} gives a creature"),
    );
    out.start.setup.players[P0.index()].permanents =
        Vec::leak(vec![Permanent::new(def.name).tapped()]);
    if let (Some(kind), false) = (counter, token) {
        let host = Permanent::new(props::VANILLA.card).counters(kind, 1);
        let mine = &mut out.start.setup.players[P0.index()];
        mine.permanents = Vec::leak([mine.permanents, &[host]].concat());
    } else if token {
        // Neither oracle can start with a token in play, so a card creates one a turn before.
        let mut lands = crate::CARDS
            .get(names::RAISE_THE_ALARM)
            .and_then(|card| lands_for_mana_spent(card.front().cost, ManaCost::NONE))
            .unwrap_or_default();
        if color == ManaColor::White {
            return;
        }
        let mine = &mut out.start.setup.players[P0.index()];
        lands.extend(mine.permanents);
        mine.permanents = Vec::leak(lands);
        out.start.setup.players[P1.index()].permanents = &[];
        out.cast(def, P0, names::RAISE_THE_ALARM);
        out.stimuli
            .push(Stimulus::PassUntil(TURN + 2, TurnStep::PrecombatMain));
    } else {
        return;
    }
    spend(cards, def, out, color, 0, openings);
}

/// "Add one mana of any color in your commander's color identity" in a Commander game: the
/// commander is white, so the pool holds one white mana. The live two-player generator has no
/// commander, and the ability then makes none.
pub(in crate::derive) fn commander_mana(def: &'static CardDef, number: usize) -> Option<Scenario> {
    let index = def.front().abilities.iter().position(|a| {
        battlefield_mana(a)
            && a.cost().mana.is_zero()
            && matches!(
                a.product(),
                [Term {
                    kinds: Kinds::CommanderIdentity,
                    ..
                }]
            )
    })?;
    let name = format!("{PREFIX} {number}: tap for a color of the commander on the battlefield");
    Some(
        Scenario::new(name.leak())
            .seats(3)
            .format(GameFormat::Commander)
            .at(1, P0, TurnStep::PrecombatMain)
            .command_zone(P0, &[props::FLIER.card])
            .command_zone(P1, &[props::VANILLA.card])
            .command_zone(P2, &[props::GREEN_CREATURE.card])
            .battlefield(P0, Vec::leak(vec![def.name]))
            .library(P0, &[names::ISLAND; 2])
            .library(P1, &[names::PLAINS; 2])
            .library(P2, &[names::FOREST; 2])
            .actions(Vec::leak(vec![
                ME.activates(def.name, u8::try_from(index).ok()?),
            ])),
    )
}
