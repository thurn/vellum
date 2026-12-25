//! What the mana of a card's tokens pays for, when the token comes from an event that no recipe
//! for tokens reaches, such as a Treasure created whenever another creature dies.
//!
//! One of the card's scenarios already plays that event. Its position, with every land that
//! could pay for the spell left out, goes on until the token can pay for a spell, and nothing
//! else its controller has makes that mana.

use std::collections::BTreeSet;

use vellum_card::{
    Ability, AbilityKind, CardDef, CostAction, FaceIx, ManaColor, ManaCost, Seat, Subject,
    TriggerEvent, Types,
};
use vellum_engine::{CardTable, TurnStep, Zone};
use vellum_scenario::{Action, Live, P0, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, THEM};

use super::Generator;
use super::play::{Stimulus, Walk};
use super::position::Place;
use super::recipe::{
    Opening, colorless_ability_spender, mana_payment, matches, one_colored_spell, restricted_card,
};
use crate::{CARDS, names, scenario_names};

/// How many scenarios that create the token are tried before giving up on it.
const MOST_TRIED: usize = 12;

/// How many sources of the token's color are taken out of a position, one at a time.
const MOST_REMOVED: usize = 12;

/// A position whose actions create the token, with nothing else that makes its color.
struct Created {
    start: Scenario,
    controller: Seat,
    tokens: u8,
    /// How many lands and other mana sources `controller` has beside the tokens.
    sources: u8,
    /// The turn and the step in which the token can first pay for a spell, unless that is now.
    wait: Option<(u16, TurnStep)>,
}

impl Generator<'_> {
    /// Spend the mana of each token that no scenario above spent.
    pub(super) fn token_mana(&mut self) {
        for &token in self.def.tokens {
            let Some((ability, color)) = (token.front().abilities.iter())
                .find_map(|ability| Some((ability, mana_payment(ability)?)))
            else {
                continue;
            };
            if let Some(plan) = &mut self.plan {
                // Which position creates the token is known only once it is played, but the spell
                // that the token pays for is not chosen by position, unless the token restricts
                // its mana, and then the card has no plan (`plays_for_token_mana`).
                plan.note(&one_colored_spell(self.def, color));
                plan.names([names::ISLAND, names::MANA_REFLECTION]);
                plan.names(one_colored_spell(self.def, color));
                if let Some(opening) = cast_a_red_spell(self.def, token) {
                    self.play_recipe(&opening);
                }
                continue;
            }
            let spent = format!("create {} and spend its mana", token.name);
            let activated = format!("create {} and activate a colorless ability", token.name);
            let mut names = self.generated.scenarios.iter().map(|s| s.name);
            if names.any(|n| n.contains(&spent) || n.contains(&activated)) {
                continue;
            }
            if let Some(opening) = cast_a_red_spell(self.def, token) {
                self.play_recipe(&opening);
            }
            let mut scenarios = self.generated.scenarios.clone();
            scenarios.sort_by_key(|s| s.actions.len());
            let mut tried = 0;
            for scenario in &scenarios {
                let Some(created) = self.create(scenario, token, ability, color) else {
                    continue;
                };
                tried += 1;
                let before = self.generated.scenarios.len();
                self.spend_token_mana(token, ability, color, scenario.actions, &created);
                if self.generated.scenarios.len() > before || tried == MOST_TRIED {
                    break;
                }
            }
        }
    }

    /// `scenario`'s position, changed so that only `token` makes `color`, if its actions still
    /// create the token.
    fn create(
        &self,
        scenario: &Scenario,
        token: &CardDef,
        ability: &Ability,
        color: ManaColor,
    ) -> Option<Created> {
        let actions = scenario.actions;
        let made = |start: &Scenario, seat| {
            let live = settled(self.cards, start, actions)?;
            let tokens = u8::try_from(count(&live, seat, token)).ok()?;
            (tokens > 0).then_some((live, tokens))
        };
        let mut start = Scenario {
            actions: &[],
            ..*scenario
        };
        let live = settled(self.cards, &start, actions)?;
        let controller =
            (live.state().seated().in_seat_order()).find(|&seat| count(&live, seat, token) > 0)?;
        // Any mana pays the generic part of a cost, so an Island does it as well as a Plains.
        let mut recolored = start;
        change_board(&mut recolored, controller, |board| {
            for land in board.iter_mut().filter(|p| p.card == names::PLAINS) {
                land.card = names::ISLAND;
            }
        });
        if made(&recolored, controller).is_some() {
            start = recolored;
        }
        // A sacrificed token is gone whether or not it was tapped. Doubling only the mana made
        // by tapping leaves one mana fewer in the pool when the {T} is missing.
        if ability.cost().does(CostAction::Tap) && ability.cost().does(CostAction::Sacrifice) {
            put(&mut start, controller, names::MANA_REFLECTION);
            admit(&mut start, self.def, names::MANA_REFLECTION);
        }
        for _ in 0..MOST_REMOVED {
            let (live, tokens) = made(&start, controller)?;
            let s = live.state();
            let sources: Vec<(&'static str, bool)> = (s.battlefield().iter())
                .filter(|&&slot| s.controller(slot) == controller && live.name(slot) != token.name)
                .map(|&slot| (live.name(slot), !s.object(slot).is_tapped()))
                .filter(|(card, _)| makes_mana(card))
                .collect();
            let wait = wait_for(&live, controller, token);
            let untaps = wait.is_some_and(|(number, _)| number != s.turn().number());
            let rival = (sources.iter())
                .find(|&&(card, untapped)| (untapped || untaps) && makes_color(card, color));
            if let Some(&(rival, _)) = rival {
                start = without(&start, controller, rival)?;
                continue;
            }
            // What is left of the mana that paid for the token must not pay for the spell.
            if s.player(controller).mana().amounts_u8()[color.index()] != 0 && !untaps {
                return None;
            }
            let mut left = sources.len();
            if ability.spend().is_some() {
                // The restricted spell needs every source, so leave as few as there can be.
                for &(card, _) in &sources {
                    if let Some(fewer) = without(&start, controller, card)
                        && made(&fewer, controller).is_some()
                    {
                        start = fewer;
                        left -= 1;
                    }
                }
            }
            return Some(Created {
                start,
                controller,
                tokens,
                sources: u8::try_from(left).ok()?,
                wait,
            });
        }
        None
    }

    /// Go on from `created` to spend the token's mana: on a spell that costs one mana of its
    /// color, or where the mana is restricted, on an ability that costs {C} and on a spell that
    /// the restriction accepts and that needs every source its controller has.
    fn spend_token_mana(
        &mut self,
        token: &CardDef,
        ability: &Ability,
        color: ManaColor,
        actions: &'static [Action],
        created: &Created,
    ) {
        let mut wait: Vec<Stimulus> = Vec::new();
        wait.extend(
            created
                .wait
                .map(|(turn, step)| Stimulus::PassUntil(turn, step)),
        );
        let me = Player(created.controller);
        let place = Place::Battlefield(FaceIx::FRONT);
        let mut openings = Vec::new();
        if let Some(restriction) = ability.spend() {
            if color == ManaColor::Colorless
                && created.controller == P0
                && let Some((spender, index)) = colorless_ability_spender(self.cards, self.def)
            {
                let mut start = created.start;
                put(&mut start, P0, spender);
                admit(&mut start, self.def, spender);
                let mut stimuli = wait.clone();
                stimuli.extend(vec![
                    Stimulus::Try(Action::activate(P0, spender, index));
                    usize::from(created.tokens)
                ]);
                stimuli.extend([
                    Stimulus::Try(me.can_activate(spender, false)),
                    Stimulus::Keep,
                ]);
                let label = format!(
                    "activate a colorless ability with the mana of {}",
                    token.name
                );
                openings.push((label, start, stimuli));
            }
            let price = ManaCost::generic(created.sources.saturating_add(created.tokens));
            if let Some(spell) = restricted_card(self.cards, self.def, price, restriction) {
                openings.push(cast(self.def, created, token, spell, &wait));
            }
        } else if let Some(spell) = one_colored_spell(self.def, color) {
            openings.push(cast(self.def, created, token, spell, &wait));
        }
        for (label, start, stimuli) in openings {
            self.play_opening(
                place,
                &start,
                actions,
                &label,
                &stimuli,
                &mut BTreeSet::new(),
            );
        }
    }
}

/// Whether a token of `def` makes mana that only some spells and abilities may be paid with. What
/// that mana pays for is a card that costs exactly what the token and its controller's other
/// sources make, so which card it is depends on how a scenario played.
pub(super) fn plays_for_token_mana(def: &CardDef) -> bool {
    (def.tokens.iter())
        .filter_map(|token| (token.front().abilities.iter()).find(|a| mana_payment(a).is_some()))
        .any(|ability| ability.spend().is_some())
}

/// The game after `actions` from `start`, at a decision with an empty stack.
fn settled(
    cards: &'static CardTable,
    start: &Scenario,
    actions: &'static [Action],
) -> Option<Live> {
    let mut live = Walk::new(cards, start, actions).ok()?.live;
    // The engine works out who controls what as it finds the next decision.
    live.position(Action::pass(P0)).ok()?;
    let s = live.state();
    (s.outcome().is_none() && s.stack().is_empty()).then_some(live)
}

/// How many of `token` the player at `seat` controls.
fn count(live: &Live, seat: Seat, token: &CardDef) -> u64 {
    let s = live.state();
    (s.battlefield().iter())
        .filter(|&&slot| s.controller(slot) == seat && live.name(slot) == token.name)
        .map(|&slot| s.multiplicity(slot))
        .sum()
}

/// When `controller` can first cast a spell with the mana of `token`, unless that is now.
fn wait_for(live: &Live, controller: Seat, token: &CardDef) -> Option<(u16, TurnStep)> {
    let s = live.state();
    let turn = s.turn();
    let untapped = s.battlefield().iter().any(|&slot| {
        s.controller(slot) == controller
            && live.name(slot) == token.name
            && !s.object(slot).is_tapped()
    });
    let theirs = turn.active() == controller;
    // A creature can't use its {T} in the turn it came under its controller's control.
    let sick = token.front().types.contains(Types::CREATURE);
    match (theirs && untapped && !sick, turn.step()) {
        (true, TurnStep::PrecombatMain | TurnStep::PostcombatMain) => None,
        (true, step) if step < TurnStep::PostcombatMain => {
            Some((turn.number(), TurnStep::PostcombatMain))
        }
        _ => {
            let turns = if theirs { 2 } else { 1 };
            Some((turn.number() + turns, TurnStep::PrecombatMain))
        }
    }
}

fn change_board(start: &mut Scenario, seat: Seat, change: impl FnOnce(&mut Vec<Permanent>)) {
    let mine = &mut start.setup.players[seat.index()];
    let mut board = mine.permanents.to_vec();
    change(&mut board);
    mine.permanents = Vec::leak(board);
}

/// `start` without the last `card` the player at `seat` starts with, if there is one.
fn without(start: &Scenario, seat: Seat, card: &str) -> Option<Scenario> {
    let board = start.setup.players[seat.index()].permanents;
    let at = board.iter().rposition(|p| p.card == card)?;
    let mut fewer = *start;
    change_board(&mut fewer, seat, |board| {
        board.remove(at);
    });
    // A card that has left the game this way is one the scenario no longer names.
    let remains = fewer.setup.players.iter().any(|player| {
        player.permanents.iter().any(|p| p.card == card)
            || [
                player.battlefield,
                player.hand,
                player.library,
                player.graveyard,
            ]
            .iter()
            .any(|zone| zone.contains(&card))
    });
    if !remains {
        fewer.interaction = Vec::leak(
            (fewer.interaction.iter().copied())
                .filter(|&name| name != card)
                .collect(),
        );
    }
    Some(fewer)
}

/// Cast Lightning Bolt beside a source that creates `token` whenever its controller casts such a
/// spell. The other openings cast whatever matching card comes first, and one that costs white
/// mana needs a land that would then pay for what the token's mana should.
fn cast_a_red_spell(def: &'static CardDef, token: &CardDef) -> Option<Opening> {
    let bolt = CARDS.get(names::LIGHTNING_BOLT)?;
    let listens = def.front().abilities.iter().any(|a| {
        a.trigger().is_some_and(|t| {
            t.event == TriggerEvent::Casts
                && matches!(t.subject, Subject::A(filter) if matches(filter, bolt, P0, Zone::Hand))
        }) && a.data_effects().any(|e| {
            e.any(&|e| matches!(e.created_tokens(), Some((_, made, _)) if made.name == token.name))
        })
    });
    if !listens || def.name == bolt.name {
        return None;
    }
    let place = Place::Battlefield(FaceIx::FRONT);
    let mut out = Opening::new(def, place, "cast a red spell beside the source");
    out.cast(def, P0, bolt.name);
    out.stimuli.push(Stimulus::Aim(ME.targets_player(THEM)));
    out.stimuli.push(Stimulus::Keep);
    Some(out)
}

/// Cast `spell` with the token's mana and stop with the spell on the stack.
fn cast(
    def: &CardDef,
    created: &Created,
    token: &CardDef,
    spell: &'static str,
    wait: &[Stimulus],
) -> (String, Scenario, Vec<Stimulus>) {
    let mut start = created.start;
    let hand = &mut start.setup.players[created.controller.index()].hand;
    *hand = Vec::leak([*hand, &[spell]].concat());
    admit(&mut start, def, spell);
    let mut stimuli = wait.to_vec();
    stimuli.extend([
        Stimulus::Try(Action::cast(created.controller, spell)),
        Stimulus::Announce,
    ]);
    let label = format!("cast {spell} with the mana of {}", token.name);
    (label, start, stimuli)
}

fn put(start: &mut Scenario, seat: Seat, card: &'static str) {
    change_board(start, seat, |board| board.push(Permanent::new(card)));
}

fn admit(start: &mut Scenario, def: &CardDef, card: &'static str) {
    if card != def.name && !scenario_names::is_shared(card) && !start.interaction.contains(&card) {
        start.interaction = Vec::leak([start.interaction, &[card]].concat());
    }
}

fn mana_abilities(card: &str) -> impl Iterator<Item = &'static Ability> {
    (CARDS.get(card).into_iter())
        .flat_map(|card| card.front().abilities)
        .filter(|a| a.kind() == AbilityKind::Mana && a.zones().contains(Zone::Battlefield))
}

fn makes_mana(card: &str) -> bool {
    mana_abilities(card).next().is_some()
}

/// Whether a permanent named `card` may make `color`, which one whose product the game decides
/// always may.
fn makes_color(card: &str, color: ManaColor) -> bool {
    mana_abilities(card)
        .any(|a| a.produces().includes(color) || a.produces() == vellum_card::ManaSet::NONE)
}
