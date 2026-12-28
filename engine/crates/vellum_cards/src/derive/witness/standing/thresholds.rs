//! Openings on both sides of the number in a condition: "as long as you control another
//! multicolored permanent", "can't attack unless there are seven or more cards in your
//! graveyard", "as long as your devotion to black is less than five".
//!
//! Each opening starts next to the number, where a count one higher or one lower changes
//! whether the ability applies. A count over a filter also starts one short with a permanent
//! that only a neighbour of the filter accepts.

use vellum_card::mana::devotion_symbols;
use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, Colors, Comparison, Condition, CounterKind, Filter,
    Governed, Node, Objects, PlayerDesignation, Players, Seat, Subtype, Tally, TriggerEvent, Types,
    Zone,
};
use vellum_engine::TurnStep;
use vellum_engine::card::FaceIx;
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::ME;

use super::{affected, board};
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place};
use crate::derive::recipe::{self, Opening, Recipe, source_name};
use crate::{CARDS, names, props};

/// No position is made for a larger number: it would need more permanents or cards than a
/// starting position shows clearly.
const HIGHEST: u8 = 12;

pub(super) fn openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    match place {
        Place::Battlefield(ix) => {
            for (i, ability) in def.face(ix).abilities.iter().enumerate() {
                let Some(condition) = condition_of(ability) else {
                    continue;
                };
                let source = Source {
                    def,
                    place,
                    ability,
                    index: u8::try_from(i).unwrap_or(u8::MAX),
                };
                let mut atoms = Vec::new();
                parts(condition, true, &mut atoms);
                for atom in atoms {
                    source.around(atom, out);
                }
            }
        }
        Place::Hand => enchanted_stays_tapped(def, out),
        _ => {}
    }
}

/// The condition of a static or activated ability. A trigger's is checked when its event
/// happens (`witness::trigger`), but for one about the player its creature attacks.
fn condition_of(ability: &Ability) -> Option<&'static Condition> {
    match ability.kind() {
        AbilityKind::Static => ability
            .condition()
            .or_else(|| ability.layer()?.condition.as_ref()),
        AbilityKind::Activated => ability.condition(),
        AbilityKind::Triggered => ability.condition().filter(|c| asks_defender(c)),
        _ => None,
    }
}

/// Whether `condition` asks what the player its creature attacks controls.
fn asks_defender(condition: &Condition) -> bool {
    let mut asks = false;
    condition.walk(&mut |node| {
        asks |= matches!(node, Node::Players(Players::DefendingPlayer));
    });
    asks
}

/// One comparison or test within a condition, and whether the ability applies where it holds.
#[derive(Clone, Copy)]
struct Atom {
    condition: &'static Condition,
    applies: bool,
}

/// The atoms of `condition`, each to be made true and false while the others stay false.
fn parts(condition: &'static Condition, applies: bool, out: &mut Vec<Atom>) {
    match condition {
        Condition::Not(inner) => parts(inner, !applies, out),
        Condition::Any(all) | Condition::All(all) => {
            for part in *all {
                parts(part, applies, out);
            }
        }
        _ => out.push(Atom { condition, applies }),
    }
}

/// The counts next to the number of a comparison, on each side of which it changes, with
/// whether it holds there.
fn sides(cmp: Comparison, n: u8) -> Vec<(u8, bool)> {
    let holds = |count: u8| cmp.holds(i32::from(count), i32::from(n));
    (n.saturating_sub(1)..=n.saturating_add(1))
        .filter(|&count| {
            let below = count > 0 && holds(count - 1) != holds(count);
            below || holds(count + 1) != holds(count)
        })
        .map(|count| (count, holds(count)))
        .collect()
}

struct Source {
    def: &'static CardDef,
    place: Place,
    ability: &'static Ability,
    index: u8,
}

impl Source {
    fn around(&self, atom: Atom, out: &mut Vec<Opening>) {
        match *atom.condition {
            Condition::Compare(left, cmp, Amount::Fixed(n)) if n <= HIGHEST => match left {
                Amount::Counters(Objects::This, kind) => self.counters(atom, kind, cmp, n, out),
                Amount::Count(objects) => self.counted(atom, objects, cmp, n, out),
                Amount::Devotion {
                    players: Players::You,
                    colors,
                } => self.devotion(atom, colors, cmp, n, out),
                Amount::Tally(Players::You, Tally::Crimes, _) => self.one_crime(out),
                _ => {}
            },
            Condition::Is(Objects::This, Filter::WithCounter(Some(kind))) => {
                for (count, holds) in [(0, false), (1, true)] {
                    self.with_counters(atom, kind, count, holds, out);
                }
            }
            // A creature with a counter is modified and not equipped (CR 700.9). The ability
            // may be about the other creatures, so one stands beside it.
            Condition::Is(Objects::This, Filter::Equipped) => {
                self.show(false, "modified and not equipped", out, |opening| {
                    board::count_on_source(opening, self.def, self.place, CounterKind::PlusOne, 1);
                    board::add(
                        opening,
                        self.def,
                        P0,
                        Permanent::new(props::GREEN_CREATURE.card),
                    );
                    true
                });
            }
            Condition::Holds(Players::You, PlayerDesignation::CitysBlessing) => {
                self.show(!atom.applies, "without the city's blessing", out, |o| {
                    few_permanents(o);
                    true
                });
            }
            // The lands of a position are no artifacts, so nobody has a story without these.
            Condition::Holds(Players::You, PlayerDesignation::EnduringStory) => {
                self.show(atom.applies, "with an enduring story", out, |o| {
                    for _ in 0..3 {
                        let artifact = Permanent::new(names::DARKSTEEL_CITADEL).tapped();
                        board::add(o, self.def, P0, artifact);
                    }
                    true
                });
            }
            _ => {}
        }
    }

    /// The openings that show whether the ability applies, each set up by `prepare`. One that
    /// can't be set up is left out.
    fn show(
        &self,
        applies: bool,
        words: &str,
        out: &mut Vec<Opening>,
        prepare: impl Fn(&mut Opening) -> bool,
    ) {
        let new = || Opening::new(self.def, self.place, "observe the ability");
        let shown = match self.ability.kind() {
            AbilityKind::Activated => {
                let mut opening = new();
                opening.stimuli.push(if applies {
                    Stimulus::Try(Action::activate(P0, self.name(), self.index))
                } else {
                    Stimulus::Act(ME.can_activate(self.name(), false))
                });
                vec![opening]
            }
            _ if self.ability.layer().is_some() => {
                let mut opening = new();
                if self.acts_in_combat() {
                    opening.start = opening.start.at(LAST_TURN, P1, TurnStep::PrecombatMain);
                    opening.stimuli.clear();
                }
                vec![opening]
            }
            // "Can't be blocked as long as ...", "whenever this creature attacks, if ...": seen
            // where the source attacks.
            kind if kind == AbilityKind::Triggered
                || (self.ability.rule()).is_some_and(|rule| {
                    matches!(rule.what, Governed::BeBlocked(Objects::This))
                }) =>
            {
                (recipe::open_recipe(self.def, self.place, Recipe::Attack(P0)))
                    .into_iter()
                    .collect()
            }
            _ => recipe::static_openings(self.def, self.place, self.ability),
        };
        for mut opening in shown {
            // Where the condition fails too: a permanent that a neighbour changes there.
            if let Some(layer) = self.ability.layer() {
                affected::beside(&mut opening, self.def, layer);
            }
            if !prepare(&mut opening) {
                continue;
            }
            opening.label = format!("{} {words}", opening.label);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }

    /// Whether the source has or gives an ability that triggers as combat begins. `XMage` plays
    /// a turn past the end of a scenario, and would ask for a target that no scenario names, so
    /// such a card is observed on the opponent's turn.
    fn acts_in_combat(&self) -> bool {
        let Place::Battlefield(ix) = self.place else {
            return false;
        };
        let face = self.def.face(ix);
        (face.abilities.iter().chain(face.grants)).any(|ability| {
            ability
                .trigger()
                .is_some_and(|t| t.event == TriggerEvent::Step(TurnStep::BeginningOfCombat))
        })
    }

    fn name(&self) -> &'static str {
        source_name(self.def, self.place)
    }

    fn counters(
        &self,
        atom: Atom,
        kind: CounterKind,
        cmp: Comparison,
        n: u8,
        out: &mut Vec<Opening>,
    ) {
        for (count, holds) in sides(cmp, n) {
            self.with_counters(atom, kind, count, holds, out);
        }
    }

    fn with_counters(
        &self,
        atom: Atom,
        kind: CounterKind,
        count: u8,
        holds: bool,
        out: &mut Vec<Opening>,
    ) {
        let words = format!("with {count} counters");
        self.show(holds == atom.applies, &words, out, |opening| {
            board::count_on_source(opening, self.def, self.place, kind, count);
            true
        });
    }

    fn counted(
        &self,
        atom: Atom,
        objects: &'static Objects,
        cmp: Comparison,
        n: u8,
        out: &mut Vec<Opening>,
    ) {
        if let Some(counted) = board::permanents(*objects) {
            self.permanents(atom, counted, cmp, n, out);
            return;
        }
        match *objects {
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::You,
                filter,
            } => {
                let Some(card) = board::graveyard_card(self.def, filter) else {
                    return;
                };
                for (count, holds) in sides(cmp, n) {
                    let words = format!("with {count} counted cards in the graveyard");
                    self.show(holds == atom.applies, &words, out, |opening| {
                        opening.start.setup.players[P0.index()].graveyard =
                            Vec::leak(vec![card; usize::from(count)]);
                        // With none counted, no scenario names the card.
                        if count > 0 {
                            opening.admit(self.def, card);
                        }
                        true
                    });
                }
            }
            Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::You,
                filter: Filter::Any,
            } => {
                for (count, holds) in sides(cmp, n) {
                    let words = format!("with {count} cards in hand");
                    self.show(holds == atom.applies, &words, out, |opening| {
                        opening.start.setup.players[P0.index()].hand =
                            Vec::leak(vec![names::ISLAND; usize::from(count)]);
                        true
                    });
                }
            }
            _ => {}
        }
    }

    fn permanents(
        &self,
        atom: Atom,
        (filter, other): (Filter, bool),
        cmp: Comparison,
        n: u8,
        out: &mut Vec<Opening>,
    ) {
        let several = board::several(usize::from(n));
        let partners = board::partners(self.def, filter, several);
        let matching = partners.as_ref().map(|p| p.matching);
        let sides = sides(cmp, n);
        // The usual position gives the opponent some of the permanents counted.
        let of_defender = self.ability.condition().is_some_and(asks_defender);
        let clear = |opening: &mut Opening| {
            if of_defender {
                board::clear_opponent(opening, filter);
            }
        };
        for &(count, holds) in &sides {
            let words = format!("with {count} counted permanents");
            self.show(holds == atom.applies, &words, out, |opening| {
                clear(opening);
                let counted = (filter, other);
                board::set_count(opening, self.def, counted, matching, usize::from(count))
            });
        }
        let Some(&(count, holds)) = sides.first() else {
            return;
        };
        // What the source's own controller has is not counted.
        let ours = matching.filter(|_| of_defender).map(|(_, p)| (P0, p));
        for near in partners.into_iter().flat_map(|p| p.near).chain(ours) {
            let words = format!("with {count} counted permanents and {}", near.1.card);
            self.show(holds == atom.applies, &words, out, |opening| {
                clear(opening);
                let counted = (filter, other);
                let set =
                    board::set_count(opening, self.def, counted, matching, usize::from(count));
                board::add(opening, self.def, near.0, near.1);
                set
            });
        }
    }

    /// Devotion counts the mana symbols of `colors` in the costs of permanents, the source's own
    /// included (CR 700.5).
    fn devotion(&self, atom: Atom, colors: Colors, cmp: Comparison, n: u8, out: &mut Vec<Opening>) {
        let symbols = |name: &str| {
            CARDS
                .get(name)
                .map_or(0, |card| devotion_symbols(card.front().cost, colors))
        };
        let own = symbols(self.def.name);
        let Some(partner) = recipe::plain_cards()
            .chain(crate::derive::partner_cards().iter().map(|card| card.name))
            .find(|&name| {
                name != self.def.name
                    && symbols(name) == 1
                    && CARDS.get(name).is_some_and(|card| {
                        let face = card.front();
                        face.types.contains(Types::CREATURE)
                            && face.abilities.is_empty()
                            && face.toughness.is_some_and(|toughness| toughness > 0)
                    })
            })
        else {
            return;
        };
        for (count, holds) in sides(cmp, n) {
            let Some(add) = u32::from(count).checked_sub(own) else {
                continue;
            };
            let words = format!("with devotion of {count}");
            self.show(holds == atom.applies, &words, out, |opening| {
                for _ in 0..add {
                    board::add(opening, self.def, P0, Permanent::new(partner));
                }
                true
            });
        }
    }

    /// Player 0 commits one crime by targeting the opponent or something of theirs, and none by
    /// targeting their own creature (CR 700.13).
    fn one_crime(&self, out: &mut Vec<Opening>) {
        if self.def.name == names::LIGHTNING_BOLT {
            return;
        }
        let mut opening = Opening::new(self.def, self.place, "commit at most one crime");
        opening.permanent(P0, names::MOUNTAIN);
        opening.cast(self.def, P0, names::LIGHTNING_BOLT);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Leave player 0 with three lands and what isn't a land, far below the ten permanents that
/// give the city's blessing.
fn few_permanents(opening: &mut Opening) {
    let setup = &mut opening.start.setup.players[P0.index()];
    let is_land = |p: &Permanent| {
        CARDS
            .get(p.card)
            .is_some_and(|card| card.front().types.contains(Types::LAND))
    };
    let mut lands = 0;
    let mut permanents = setup.permanents.to_vec();
    permanents.retain(|p| {
        lands += usize::from(is_land(p));
        !is_land(p) || lands <= 3
    });
    setup.permanents = Vec::leak(permanents);
}

/// "As long as you control another snow permanent, enchanted creature doesn't untap during its
/// controller's untap step": player 0 casts the Aura on the opponent's tapped creature, with
/// the number of permanents on each side of the condition's, and the opponent's turn begins.
fn enchanted_stays_tapped(def: &'static CardDef, out: &mut Vec<Opening>) {
    let front = def.face(FaceIx::FRONT);
    if !board::has_subtype(front, Subtype::Aura) {
        return;
    }
    for ability in front.abilities {
        let stays = ability.rule().is_some_and(|rule| {
            matches!(rule.what, Governed::UntapInUntapStep(Objects::AttachedTo))
        });
        let Some(Condition::Compare(Amount::Count(objects), cmp, Amount::Fixed(n))) =
            ability.condition().filter(|_| stays)
        else {
            continue;
        };
        let Some((filter, other)) = board::permanents(**objects) else {
            continue;
        };
        let Some(partners) = board::partners(def, filter, board::several(usize::from(*n))) else {
            continue;
        };
        let start = |count: u8, near: Option<(Seat, Permanent)>| {
            let mut opening = Opening::new(
                def,
                Place::Hand,
                format!("enchant a tapped creature with {count} counted permanents"),
            );
            let counted = (filter, other);
            let matching = Some(partners.matching);
            let set = board::set_count(&mut opening, def, counted, matching, usize::from(count));
            if let Some((player, permanent)) = near {
                opening.label = format!("{} and {}", opening.label, permanent.card);
                board::add(&mut opening, def, player, permanent);
            }
            opening
                .stimuli
                .push(Stimulus::Try(Action::cast(P0, def.name)));
            opening.aim(P0, props::VANILLA.card);
            opening.stimuli.extend([
                Stimulus::PassUntil(LAST_TURN, TurnStep::Upkeep),
                Stimulus::Keep,
            ]);
            // The creature starts tapped, and would untap as its controller's turn begins.
            board::retain(&mut opening, P1, |p| p.tapped || !board::is_creature(p));
            set.then_some(opening)
        };
        let sides = sides(*cmp, *n);
        out.extend(sides.iter().filter_map(|&(count, _)| start(count, None)));
        if let Some(&(count, _)) = sides.first() {
            let near = partners.near.iter();
            out.extend(near.filter_map(|&near| start(count, Some(near))));
        }
    }
}
