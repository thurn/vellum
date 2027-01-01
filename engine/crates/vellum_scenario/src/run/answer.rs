//! The choice a scripted action names, found among a decision's candidates.

use vellum_engine::card::{ChosenKind, FaceIx, ManaSet, Prompt, Purpose, Types};
use vellum_engine::chosen::ChosenValue;
use vellum_engine::state::{CastStep, Pending};
use vellum_engine::table::{is_consumed, is_simple};
use vellum_engine::{
    Choice, Decision, DecisionKind, GameTable, Layout, Opt, Scratch, Seat, State, Zone, view,
};

use super::Runner;
use crate::{Action, DamageSplit, Forced, Pick};

/// The first option of `d` that `pick` accepts.
pub(super) fn option_index<L: Layout>(
    d: &Decision<L>,
    mut pick: impl FnMut(Opt<L>) -> bool,
) -> Option<Choice> {
    (0..d.len() as u16)
        .map(Choice)
        .find(|&c| d.candidates.option(c).is_some_and(&mut pick))
}

/// Order in which [`cast_option`] breaks ties between casts of the same card, face and costs
/// from different zones, so the choice does not depend on slot numbering. Hand comes first,
/// since a player who holds a copy casts it before spending a graveyard or exile permission.
pub(super) fn cast_zone_rank(zone: Zone) -> u8 {
    match zone {
        Zone::Hand => 0,
        Zone::Exile => 1,
        Zone::Graveyard => 2,
        Zone::Library => 3,
        Zone::Command => 4,
        Zone::Battlefield => 5,
        Zone::Stack => 6,
        Zone::Outside => 7,
        Zone::Merged => 8,
        Zone::Ante => 9,
        Zone::Nowhere => 10,
    }
}

/// Slot-independent order for breaking ties when a scripted pick or action names a card
/// without distinguishing between two non-interchangeable copies (for example, a tapped and
/// an untapped permanent of the same name).
fn object_order<L: Layout>(s: &State<L>, slot: L::Slot) -> (u8, usize, usize) {
    let object = s.object(slot);
    let zone = object.zone();
    let owner = object.owner().map_or(usize::MAX, Seat::index);
    let place = match zone {
        Zone::Battlefield => s
            .battlefield()
            .iter()
            .position(|&other| other == slot)
            .unwrap_or(usize::MAX),
        Zone::Graveyard => object
            .owner()
            .and_then(|p| s.graveyard(p).iter().position(|&other| other == slot))
            .unwrap_or(usize::MAX),
        Zone::Library => object
            .owner()
            .and_then(|p| s.library_from_top(p).position(|other| other == slot))
            .unwrap_or(usize::MAX),
        Zone::Stack => s
            .stack()
            .iter()
            .position(|entry| entry.spell().is_some_and(|r| r.slot == slot))
            .unwrap_or(usize::MAX),
        _ => usize::MAX,
    };
    let owner_key = if zone == Zone::Battlefield { 0 } else { owner };
    (cast_zone_rank(zone), owner_key, place)
}

/// The option of `d` that `accepts` accepts, breaking ties between object-bearing options in
/// [`object_order`] instead of the slot-ordered position in `d.candidates`.
fn object_option<L: Layout>(
    s: &State<L>,
    d: &Decision<L>,
    mut accepts: impl FnMut(Opt<L>) -> bool,
) -> Option<Choice> {
    (0..d.len() as u16)
        .map(Choice)
        .filter_map(|c| {
            let option = d.candidates.option(c)?;
            if !accepts(option) {
                return None;
            }
            let key = option
                .object_named(s)
                .map_or((u8::MAX, usize::MAX, usize::MAX), |slot| {
                    object_order(s, slot)
                });
            Some((key, c))
        })
        .min_by_key(|&(key, _)| key)
        .map(|(_, c)| c)
}

/// The option of `d` that casts a matching card, preferring zones in [`cast_zone_rank`] order
/// and breaking intra-zone ties in [`object_order`] instead of slot order.
fn cast_option<L: Layout>(
    s: &State<L>,
    d: &Decision<L>,
    mut accepts: impl FnMut(Opt<L>) -> bool,
) -> Option<Choice> {
    object_option(s, d, |o| matches!(o, Opt::Cast { .. }) && accepts(o))
}

/// The choice that answers `d` as `action` would in a scenario, if `d` offers it, for an
/// action that answers one decision: playing a land, casting, activating, turning face up,
/// taking the companion action or an answer. Whose decision it is and of what kind is the
/// caller's to check. For scripts that drive agents in place of the runner, such as the UI
/// fixtures' boards.
pub fn answer<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    action: &Action,
) -> Option<Choice> {
    match *action {
        Action::Answer { pick, .. } => pick_in(t, s, d, pick),
        Action::Cast { .. } => cast_option(s, d, |o| takes(t, s, action, o)),
        _ => object_option(s, d, |o| takes(t, s, action, o)),
    }
}

pub(super) fn cast_from<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    action: &Action,
) -> Option<Zone> {
    match action {
        Action::Cast { .. } | Action::PlayLand { .. } => {
            match d.candidates.option(answer(t, s, d, action)?)? {
                Opt::Cast { slot, .. } | Opt::PlayLand(slot) => Some(s.object(slot).zone()),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The name of the land face `face` of the card in `slot`, which [`Action::PlayLand`] plays by it.
pub(crate) fn further_land<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    slot: L::Slot,
    face: FaceIx,
) -> Option<&'static str> {
    s.card_def(t, slot).map(|def| def.face_name(face))
}

/// The name of the land face that the option `o` plays, where the card goes by another name: a
/// back face.
pub(crate) fn other_land_face<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    o: Opt<L>,
) -> Option<&'static str> {
    let (slot, name) = match o {
        Opt::PlayLand(slot) => {
            let def = s.card_def(t, slot)?;
            let land = def
                .faces
                .iter()
                .find(|face| face.types.contains(Types::LAND))?;
            (slot, land.name)
        }
        Opt::PlayLandFace { slot, face } => (slot, further_land(t, s, slot, face)?),
        _ => return None,
    };
    (name != s.name(t, slot)).then_some(name)
}

/// The owner of the card that `action` takes from a cast offer, where `d` also offers a card
/// of the same name that another player owns: the name alone then does not say which.
pub(super) fn cast_owner<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    action: &Action,
) -> Option<Seat> {
    let &Action::Answer {
        pick: pick @ Pick::Cast { card, .. },
        ..
    } = action
    else {
        return None;
    };
    if d.kind != DecisionKind::CastOffer {
        return None;
    }
    let choice = pick_in(t, s, d, pick)?;
    let asked = asked_position(t, s);
    let s = asked.as_deref().unwrap_or(s);
    let owner_at = |c| match d.candidates.option(c)? {
        Opt::Cast { slot, .. } if s.name(t, slot) == card => s.object(slot).owner(),
        _ => None,
    };
    let owner = owner_at(choice)?;
    (0..d.len())
        .any(|i| owner_at(Choice::at(i)).is_some_and(|other| other != owner))
        .then_some(owner)
}

/// Whether `o` is the priority option `action` takes: playing, casting, activating or turning
/// face up its card.
fn takes<L: Layout>(t: &GameTable, s: &State<L>, action: &Action, o: Opt<L>) -> bool {
    let name = |slot| s.name(t, slot);
    match *action {
        // A card with two faces that are lands is named by the face it is played with.
        Action::PlayLand { card, .. } => match o {
            Opt::PlayLand(slot) => name(slot) == card,
            Opt::PlayLandFace { slot, face } => further_land(t, s, slot, face) == Some(card),
            _ => false,
        },
        Action::Cast {
            card, face, costs, ..
        } => matches!(o, Opt::Cast { slot, how }
            if name(slot) == card && how.face() == face && how.costs() == costs),
        Action::Activate { card, ability, .. } => match o {
            Opt::Activate { slot, ability: a } => name(slot) == card && a == ability,
            // A mana ability activated at priority is offered as the mana it makes
            // (`Profile::taps_mana`): the one kind this ability makes. A source's mana ability
            // that sacrifices it, beside one that costs {T} alone, is offered as
            // `Opt::Activate` instead, and the color names the other.
            Opt::Mana { slot, color } => {
                name(slot) == card
                    && s.abilities(t, slot).any(|(ix, a)| {
                        ix == ability
                            && a.produces().colors == ManaSet::one(color).colors
                            && !((is_consumed(a) || a.spend().is_some())
                                && s.abilities(t, slot).any(|(_, other)| {
                                    is_simple(other)
                                        && (is_consumed(a)
                                            || other.produces().colors & a.produces().colors != 0)
                                }))
                    })
            }
            _ => false,
        },
        Action::TurnFaceUp { card, .. } => {
            matches!(o, Opt::TurnFaceUp(slot) if name(slot) == card)
        }
        Action::Unlock { card, door, .. } => matches!(o, Opt::Unlock { slot, door: d }
            if name(slot) == card && s.copiable(slot).turned(t, d.face()).name(t) == door),
        Action::Companion { .. } => matches!(o, Opt::Companion),
        Action::PayLifeForMana { life, color, .. } => o == Opt::PayLifeForMana { life, color },
        Action::PlotTop { card, .. } => {
            matches!(o, Opt::PlotTop(slot) if name(slot) == card)
        }
        Action::CancelDelayed { card, .. } => {
            matches!(o, Opt::CancelDelayed(at) if s.delayed_card(t, at) == card)
        }
        Action::EndEffect { card, .. } => {
            matches!(o, Opt::EndEffect(at) if s.effect_card(t, at) == card)
        }
        _ => false,
    }
}

/// What a priority action takes, as a failure names it.
pub(super) fn taking(action: &Action) -> String {
    match *action {
        Action::PlayLand { card, .. } => format!("playing {card}"),
        Action::Cast {
            card, face, costs, ..
        } => format!(
            "casting {card} (face {}, costs {:#b})",
            face.get(),
            costs.bits()
        ),
        Action::Activate { card, ability, .. } => {
            format!("activating {card}'s ability {ability:?}")
        }
        Action::TurnFaceUp { card, .. } => format!("turning {card} face up"),
        Action::Unlock { card, door, .. } => format!("unlocking {door} of {card}"),
        Action::PlotTop { card, .. } => format!("plotting {card} from the library"),
        Action::CancelDelayed { card, .. } => format!("paying to stop {card}"),
        Action::EndEffect { card, .. } => format!("paying to end the effect of {card}"),
        Action::PayLifeForMana { life, color, .. } => {
            format!("paying {life} life for {color:?} mana")
        }
        Action::Companion { .. } => "putting the companion into hand".to_owned(),
        action => format!("{action:?}"),
    }
}

/// The option of `d` that picks `player`: what an attacker attacks among several defending
/// players (see CR 802.3), or else a player as a target.
fn player_pick<L: Layout>(d: &Decision<L>, player: Seat) -> Option<Choice> {
    option_index(d, |o| matches!(o, Opt::AttackPlayer(p) if p == player))
        .or_else(|| option_index(d, |o| o == Opt::Player(player)))
}

/// Whether `option` unlocks or locks the door `door` of a Room `card`.
fn is_door<L: Layout>(t: &GameTable, s: &State<L>, option: Opt<L>, card: &str, door: &str) -> bool {
    matches!(option, Opt::Unlock { slot, door: half } | Opt::Lock { slot, door: half }
        if s.name(t, slot) == card
            && s.copiable(slot).turned(t, half.face()).name(t) == door)
}

/// The position a paused resolution asks its question in. `s` is the one before the
/// resolution began, so a slot the candidates name may hold another card there, as after a
/// shuffle, or nothing yet, as for a token the resolution created before it asked: names are
/// read here. `None` where no resolution is paused.
pub(crate) fn asked_position<L: Layout>(t: &GameTable, s: &State<L>) -> Option<Box<State<L>>> {
    if !matches!(s.pending(), Pending::Resolving(_)) {
        return None;
    }
    let mut scratch = Scratch::unchecked();
    Some(Box::new(view(s, t, &mut scratch).clone()))
}

/// The option of `d` that `pick` names.
pub(super) fn pick_in<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    pick: Pick,
) -> Option<Choice> {
    let asked = matches!(pick, Pick::Card { .. } | Pick::Cast { .. })
        .then(|| asked_position(t, s))
        .flatten();
    pick_among(t, asked.as_deref().unwrap_or(s), d, pick)
}

/// [`pick_in`], where `s` holds the names of the cards that `d` offers.
fn pick_among<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    pick: Pick,
) -> Option<Choice> {
    let wanted = match pick {
        // A card name is offered by number, as a catalog lists it.
        Pick::Card { card }
            if matches!(
                d.prompt.purpose,
                Purpose::CardName | Purpose::CardNameOfKind
            ) =>
        {
            return option_index(d, |o| {
                matches!(o, Opt::Number(n) if ChosenValue::<L>::of_number(
                    ChosenKind::CardName,
                    vellum_engine::UnsignedNumber::to_u16_saturating(n),
                )
                    .is_some_and(|value| value.name(t) == card))
            });
        }
        Pick::Card { card } if d.prompt.purpose == Purpose::Wish => {
            return option_index(d, |o| match o {
                Opt::Number(index) => t
                    .sideboard_card::<L::Card>(
                        d.player,
                        vellum_engine::UnsignedNumber::to_u8_saturating(index),
                    )
                    .is_some_and(|found| t.def(found).name == card),
                // A face-up card in exile, offered beside the sideboard's.
                Opt::Object(slot) => s.name(t, slot) == card,
                _ => false,
            });
        }
        // A land back face that a card may be played as is named by that face, which tells it
        // from casting the card.
        Pick::Card { card }
            if option_index(d, |o| other_land_face(t, s, o) == Some(card)).is_some() =>
        {
            return option_index(d, |o| other_land_face(t, s, o) == Some(card));
        }
        Pick::Card { card } => {
            return (0..d.len() as u16)
                .map(Choice)
                .filter_map(|c| {
                    let slot = d
                        .candidates
                        .object(c)
                        .or_else(|| d.candidates.option(c).and_then(|o| o.object_named(s)))?;
                    let name = (d.candidates.option(c))
                        .and_then(|o| departed_source_name(t, s, o))
                        .unwrap_or_else(|| s.name(t, slot));
                    (name == card).then_some((object_order(s, slot), c))
                })
                .min_by_key(|&(key, _)| key)
                .map(|(_, c)| c);
        }
        Pick::Trigger { card, ability } if d.kind == DecisionKind::TriggerOrder => {
            return option_index(d, |o| trigger_identity(t, s, o) == Some((card, ability)));
        }
        Pick::Trigger { .. } => return None,
        Pick::Band { card, first } => {
            return object_option(s, d, |o| {
                matches!(o, Opt::Attack { slot, band: Some(leader) }
                if s.name(t, slot) == card
                    && first.map_or(slot == leader, |name| {
                        slot != leader && s.name(t, leader) == name
                    }))
            });
        }
        Pick::AttackAll { card } => {
            return object_option(
                s,
                d,
                |o| matches!(o, Opt::AttackAll(slot) if s.name(t, slot) == card),
            );
        }
        Pick::Door { card, door } => {
            return object_option(s, d, |o| is_door(t, s, o, card, door));
        }
        Pick::Cast { card, face, costs } => {
            return cast_option(s, d, |o| {
                matches!(o, Opt::Cast { slot, how }
                if s.name(t, slot) == card && how.face() == face && how.costs() == costs)
            });
        }
        Pick::Pass => Opt::Pass,
        Pick::Number { n } if matches!(d.candidates, vellum_engine::Candidates::NumberRange(_)) => {
            let choice = Choice::Number(n);
            return d.candidates.option(choice).map(|_| choice);
        }
        Pick::Number { n } => Opt::Number(<L::Count as vellum_engine::Number>::try_from_u64(n)?),
        Pick::Yes => Opt::Yes,
        Pick::No => Opt::No,
        Pick::Keep => Opt::Keep,
        Pick::Mulligan => Opt::Mulligan,
        Pick::FreeMulligan => Opt::FreeMulligan,
        Pick::Done => Opt::Done,
        Pick::Player { player } => return player_pick(d, player),
        Pick::DefendingPlayer => Opt::Defender(None),
        // A plan past what the layout's index names is no option.
        Pick::Plan { i } => Opt::Plan(L::Index::try_from(usize::from(i)).ok()?),
        Pick::Named { name } => return named_pick(t, s, d, name),
    };
    option_index(d, |o| o == wanted)
}

/// The option of `d` that stands for the value named `name`: a dungeon, a room, a token to create,
/// a card to copy or a value of a catalog.
fn named_pick<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    d: &Decision<L>,
    name: &'static str,
) -> Option<Choice> {
    if matches!(
        d.prompt.purpose,
        Purpose::Dungeon | Purpose::Room | Purpose::CreateTokenKind | Purpose::CardToCopy
    ) {
        return option_index(d, |o| match o {
            Opt::Number(n) => {
                let n = vellum_engine::UnsignedNumber::to_u8_saturating(n);
                crate::script::value_name(t, s, d, n) == Some(name)
            }
            _ => false,
        });
    }
    let kind = ChosenKind::of_purpose(d.prompt.purpose)?;
    option_index(d, |o| match o {
        Opt::Number(n) => {
            let n = vellum_engine::UnsignedNumber::to_u16_saturating(n);
            ChosenValue::<L>::of_number(kind, n).is_some_and(|v| v.name(t) == *name)
        }
        _ => false,
    })
}

/// The name of the source of the ability on the stack that `option` offers, once the source has
/// left: the one the trace's stack gives the ability. The card may have another, as one that was
/// a copy has.
pub(crate) fn departed_source_name<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    option: Opt<L>,
) -> Option<&'static str> {
    let Opt::Ability(place) = option else {
        return None;
    };
    let entry = s.stack().get(Into::<usize>::into(place))?;
    let left = entry.source().is_some_and(|source| !s.is_current(source));
    left.then(|| t.def(entry.card()).face_name(entry.face()))
}

/// The face and ability that define the trigger, even if its source has since changed.
pub(crate) fn trigger_identity<L: Layout>(
    t: &GameTable,
    s: &State<L>,
    option: Opt<L>,
) -> Option<(&'static str, u8)> {
    let Opt::Trigger(i) = option else {
        return None;
    };
    let of = s.triggers().get(Into::<usize>::into(i))?.of;
    Some((t.def(of.card).face_name(of.face), of.ability.number()))
}

/// A decision as a scenario author reads it.
pub fn describe<L: Layout>(t: &GameTable, s: &State<L>, d: &Decision<L>) -> String {
    let asked = asked_position(t, s);
    let s = asked.as_deref().unwrap_or(s);
    let candidates: Vec<String> = (0..d.len() as u16)
        .map(|i| {
            let c = Choice(i);
            match (d.candidates.object(c), d.candidates.option(c)) {
                (Some(slot), _) => s.name(t, slot).to_string(),
                (_, Some(Opt::Number(index))) if d.prompt.purpose == Purpose::Wish => t
                    .sideboard_card::<L::Card>(
                        d.player,
                        vellum_engine::UnsignedNumber::to_u8_saturating(index),
                    )
                    .map_or_else(
                        || format!("Number({index})"),
                        |card| t.def(card).name.to_owned(),
                    ),
                (_, Some(o)) => match o.object_named(s) {
                    Some(slot) => format!("{o:?} ({})", s.name(t, slot)),
                    None => format!("{o:?}"),
                },
                (None, None) => unreachable!("a choice within the candidates"),
            }
        })
        .collect();
    let turn = s.turn();
    let whose = if d.decider == d.player {
        String::new()
    } else {
        format!(" for player {}", d.player)
    };
    format!(
        "player {}{whose} {:?} ({}) in turn {} {:?}, among [{}]",
        d.decider,
        d.kind,
        d.prompt.purpose.name(),
        turn.number(),
        turn.step(),
        candidates.join(", ")
    )
}

/// The mode's symbols let an oracle pre-float the right colors before choosing the mode.
/// Each mode of a spell with escalate costs what escalate says, but for the first one chosen (see
/// CR 702.120a), and no mana where escalate asks for cards or creatures. An oracle that is told of
/// costs asks for another mode where this engine has none left that the caster can pay for.
fn mode_costs<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    purpose: Option<Purpose>,
) -> impl Iterator<Item = String> + use<L> {
    let first = !matches!(s.pending(), Pending::Casting(c)
        if matches!(c.step, CastStep::Modes(picks) if !picks.is_empty()));
    purpose
        .filter(|&purpose| purpose == Purpose::Modes)
        .and_then(|_| s.stack().last())
        .and_then(|entry| entry.ability_in(t))
        .and_then(|ability| {
            let modal = ability.modes()?;
            let costed = modal.has_mode_costs() || ability.escalation_part().is_some();
            costed.then_some(modal)
        })
        .into_iter()
        .flat_map(move |modal| modal.modes.iter().map(move |mode| (modal, mode)))
        .map(move |(modal, mode)| {
            vellum_card_text::mana_text(if modal.escalates() && !first {
                modal.escalate
            } else {
                mode.cost
            })
        })
}

/// The pawprints of each mode of a spell that chooses them within a budget, in printed order
/// ([`vellum_card::ModeCount::pawprints`]): an oracle may ask for modes until the budget is spent.
pub(super) fn mode_pawprints<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    purpose: Option<Purpose>,
) -> Vec<u8> {
    purpose
        .filter(|&purpose| purpose == Purpose::Modes)
        .and_then(|_| s.stack().last())
        .and_then(|entry| entry.ability_in(t))
        .and_then(vellum_engine::card::Ability::modes)
        .filter(|modal| modal.choose.budget != 0)
        .into_iter()
        .flat_map(|modal| modal.modes)
        .map(|mode| mode.pawprints)
        .collect()
}

/// The costs of the modes of a choice among them ([`mode_costs`]) and the modes chosen before
/// ([`modes_gone`]).
pub(super) fn modes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    purpose: Option<Purpose>,
) -> (Vec<String>, Vec<u8>) {
    (
        mode_costs(s, t, purpose).collect(),
        modes_gone(s, t, purpose),
    )
}

/// The printed places of the modes the ability on top of the stack can't choose because they
/// were chosen before ([`vellum_card::ModeCount::unchosen`]): an oracle may number only the rest.
fn modes_gone<L: Layout>(s: &State<L>, t: &GameTable, purpose: Option<Purpose>) -> Vec<u8> {
    let gone = purpose
        .filter(|&purpose| purpose == Purpose::Modes)
        .and_then(|_| s.stack().last())
        .and_then(|entry| {
            let modal = (entry.ability_in(t)).and_then(vellum_engine::card::Ability::modes)?;
            modal.choose.unchosen.then_some((entry, modal.choose))
        })
        .map_or(0, |(entry, choose)| match &entry.item {
            vellum_engine::state::StackItem::Triggered { of, .. } => {
                s.modes_chosen_before(of, choose.this_turn)
            }
            vellum_engine::state::StackItem::Activated { of, .. } => {
                s.modes_chosen_before(of, choose.this_turn)
            }
            vellum_engine::state::StackItem::Spell { .. } => 0,
        });
    (0..8).filter(|mode| gone & (1 << mode) != 0).collect()
}

/// The number of picks still going to hand before the library arrangement switches piles.
pub(super) fn hand_picks_remaining(prompt: &vellum_card::Prompt) -> Option<u16> {
    (prompt.purpose == Purpose::Arrange
        && prompt.part == vellum_card::Part::First
        && prompt.places[0] == vellum_card::Place::Hand)
        .then_some(prompt.most)
}

/// How much each creature is dealt.
type Shares<L> = Vec<(<L as Layout>::Slot, <L as Layout>::Count)>;

impl<L: Layout> Runner<L> {
    /// The open division of combat damage, read from the position its question shows.
    pub(super) fn damage_split(&self, shares: Option<(L::Slot, Shares<L>)>) -> Option<DamageSplit> {
        let (source, shares) = shares?;
        Some(DamageSplit {
            source: self.name(source),
            shares: shares
                .into_iter()
                .map(|(slot, amount)| {
                    (
                        self.name(slot),
                        vellum_engine::UnsignedNumber::to_u64(amount),
                    )
                })
                .collect(),
        })
    }

    /// The most targets that `d` lets an ability with "up to that many" targets have, whether or
    /// not there are so many to choose from.
    pub(super) fn target_most(&self, d: &Decision<L>) -> Option<u16> {
        let carried = d.kind == DecisionKind::TargetCount
            && (self.s.stack().last())
                .and_then(|entry| entry.ability_in(&self.t))
                .is_some_and(|ability| ability.targets().iter().any(|spec| spec.up_to_carried));
        carried.then_some(d.prompt.most)
    }

    pub(super) fn record_forced(&mut self, d: &Decision<L>, pick: Pick) {
        let turn = self.s.turn();
        let mode_cost = match pick {
            Pick::Number { n } if d.prompt.purpose == Purpose::Modes => {
                super::with_scratch(&mut self.events, |x| {
                    mode_costs(view(&self.s, &self.t, x), &self.t, Some(d.prompt.purpose))
                        .nth(usize::try_from(n).unwrap_or(usize::MAX))
                })
            }
            _ => None,
        };
        let keep_by_type_source = if d.prompt.purpose == Purpose::KeepByType {
            self.stack_items().next_back().map(|entry| entry.name)
        } else {
            None
        };
        let answer = Forced {
            turn: turn.number(),
            step: turn.step(),
            purpose: d.prompt.purpose,
            damage_split: if d.kind == DecisionKind::DamageDivision && matches!(pick, Pick::Done) {
                let shares = super::with_scratch(&mut self.events, |x| {
                    vellum_engine::inspect::combat_damage_shares(view(&self.s, &self.t, x), &self.t)
                });
                self.damage_split(shares)
            } else {
                None
            },
            source_ref: self.source_ref(d, Choice(0)),
            target_ref: self.target_ref(d, Choice(0)),
            convoke_color: super::convoke_color(d, Choice(0)),
            convoke_pair: super::convoke_pair(d, Choice(0)),
            enter_as_copy: self.enter_as_copy,
            mode_max: (d.prompt.purpose == Purpose::Modes)
                .then(|| u8::try_from(d.prompt.count).unwrap_or(u8::MAX)),
            target_most: self.target_most(d),
            mode_cost,
            modes_gone: super::with_scratch(&mut self.events, |x| {
                modes_gone(view(&self.s, &self.t, x), &self.t, Some(d.prompt.purpose))
            }),
            keep_by_type_source,
            decides_for: (d.player != d.decider).then_some(d.player),
            commanded: d.player != d.decider && self.resolves_commanded(),
            answer: Action::answer(d.decider, d.kind, pick),
        };
        self.forced.push((self.events.len(), answer));
    }
}

/// The type names an oracle can use to identify the category being offered.
pub(super) fn kept_category(prompt: Option<&Prompt>) -> Vec<&'static str> {
    let Some(prompt) = prompt.filter(|p| p.purpose == Purpose::KeepByType) else {
        return Vec::new();
    };
    Types::NAMED
        .iter()
        .filter_map(|&(kind, name)| Types(prompt.count).contains(kind).then_some(name))
        .collect()
}
