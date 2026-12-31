//! Building each candidate answer of a decision, with its label.

use vellum_card::CounterKind;
use vellum_engine::card::{
    AbilityKind, CastingIx, Castings, ChosenKind, CostAction, FaceAbility, FaceIx, ManaColor,
    ManaCost, ObjectAbility,
};
use vellum_engine::chosen::ChosenValue;
use vellum_engine::state::{FaceUpPayment, Pending, StackEntry};
use vellum_engine::{
    Candidates, Decision, GameTable, Layout, Observation, Opt, SlotId, Zone, ZoneKey,
};
use vellum_messages::{Arg, Msg};

use super::ObjectId;
use super::costs::{casting_options, for_counters, for_life, granted_flashback, option_cost};
use super::{
    Candidate, CandidateView, CastingCost, CastingName, Side, ability_order, face_name, name, side,
};

mod activate;
mod additional;
pub use additional::{additional_cost_label, asks_additional_cost};
mod ability;
use ability::ability_text;
mod activation;
mod chapter;
mod division;
mod doors;
mod form;
mod land;
mod own_faces;
mod triggers;
mod worded;
pub(super) use activate::activate;
pub use activation::activates_ninjutsu;
use activation::{activate_label, activation_mana};
pub use chapter::chapter_label;
pub use division::division_targets;
pub(crate) use doors::{choice_label, choice_source, direction, direction_player, returned_face};
pub use form::{choose_keyword_label, form_label};
pub use own_faces::{HandFace, OwnActivated, hand_face, hand_face_down, own_activated};
pub(super) use triggers::trigger;
use triggers::{cancel_delayed, end_effect};
pub(crate) use worded::vote_option;
use worded::{offered_way, worded_option};

/// What each candidate of `d` is called, to the seat `obs` sees for: as the UI names the
/// human's, for the agent's decisions in a report ([`crate::ai`]).
pub fn candidate_labels<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
) -> Vec<Msg> {
    match &d.candidates {
        Candidates::Objects(_) => (d.object_candidates())
            .map(|slot| card_label(name(t, obs, slot)))
            .collect(),
        Candidates::Options(_) | Candidates::Catalog(_) | Candidates::NumberRange(_) => d
            .candidates
            .options()
            .map(|o| {
                catalog_label(t, obs, d, o)
                    .map(Msg::Literal)
                    .or_else(|| choice_label(t, obs, d, o))
                    .unwrap_or_else(|| candidate(t, obs, o).label)
            })
            .collect(),
    }
}

/// A card's name as an argument of a candidate's message: the name, which is data, or "a hidden
/// card" where the viewer cannot see it.
pub fn card_arg(name: Option<&str>) -> Arg {
    name.map_or_else(|| Msg::prompt_candidate_hidden_card().into(), Arg::from)
}

/// A card's name as a candidate's whole label: the name itself, or "a hidden card".
pub fn card_label(name: Option<&str>) -> Msg {
    name.map_or_else(Msg::prompt_candidate_hidden_card, Msg::literal)
}

/// The alternative at `index` of the choice of costs of the spell or ability being cast, as
/// its cost is written: "Blight 2", "{1}".
pub fn cost_choice_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    index: u8,
) -> Option<String> {
    vellum_engine::cost_alternative(obs.shown(), t, index).map(vellum_card_text::render_cost)
}

/// The way at `index` of forage's two (see CR 701.61a), as its cost is written: exiling cards
/// of the graveyard, then sacrificing a Food.
pub fn forage_label(index: u8) -> Option<String> {
    [
        vellum_card::Cost::FORAGE_EXILE,
        vellum_card::Cost::FORAGE_SACRIFICE,
    ]
    .get(usize::from(index))
    .map(vellum_card_text::render_cost)
}

/// What candidate `o` of `d` is called where `d` asks for a value of a catalog: the value's
/// name ("Red", "Goblin", "Counterspell", "Another card") in place of its number.
#[allow(clippy::too_many_lines, reason = "one branch for each purpose")]
pub fn catalog_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    o: Opt<L>,
) -> Option<String> {
    if d.prompt.purpose == vellum_card::Purpose::Modes
        && let Opt::Number(index) = o
    {
        return super::rules_text::mode_label(
            t,
            obs,
            vellum_engine::UnsignedNumber::to_u8_saturating(index),
        );
    }
    if d.prompt.purpose == vellum_card::Purpose::Dungeon
        && let Opt::Number(number) = o
    {
        return t
            .dungeon::<L::Card>(vellum_engine::UnsignedNumber::to_u8_saturating(number))
            .map(|(_, def)| def.name.to_owned());
    }
    if let vellum_card::Purpose::CreateTokenKind | vellum_card::Purpose::CardToCopy =
        d.prompt.purpose
        && let Opt::Number(number) = o
    {
        let number = vellum_engine::UnsignedNumber::to_u8_saturating(number);
        return t
            .offered_token(d.prompt, number)
            .map(|def| def.name.to_owned());
    }
    if d.prompt.purpose == vellum_card::Purpose::CostChoice
        && let Opt::Number(index) = o
    {
        return cost_choice_label(
            t,
            obs,
            vellum_engine::UnsignedNumber::to_u8_saturating(index),
        );
    }
    if d.prompt.purpose == vellum_card::Purpose::Form
        && let Opt::Number(index) = o
    {
        return form_label(
            t,
            obs,
            d,
            vellum_engine::UnsignedNumber::to_u8_saturating(index),
        );
    }
    if d.prompt.purpose == vellum_card::Purpose::ReadAhead
        && let Opt::Number(number) = o
    {
        return chapter_label(
            t,
            obs,
            d,
            vellum_engine::UnsignedNumber::to_u8_saturating(number),
        );
    }
    if d.prompt.purpose == vellum_card::Purpose::Forage
        && let Opt::Number(index) = o
    {
        return forage_label(vellum_engine::UnsignedNumber::to_u8_saturating(index));
    }
    if d.prompt.purpose == vellum_card::Purpose::MayPayEither {
        return offered_way(t, obs, o).map(|label| crate::english().format(&label));
    }
    if let Some(label) = worded_option(d, o) {
        return Some(crate::english().format(&label));
    }
    if d.prompt.purpose == vellum_card::Purpose::ChooseKeyword
        && let Opt::Number(bit) = o
    {
        let bit = vellum_engine::UnsignedNumber::to_u8_saturating(bit);
        return Some(form::choose_keyword_label(t, obs, bit));
    }
    if let Some(label) = crate::prompt::wording::counter_kind_option(d.prompt.purpose, o) {
        return Some(crate::english().format(&label));
    }
    if d.prompt.purpose == vellum_card::Purpose::Room
        && let Opt::Number(index) = o
    {
        return super::rules_text::room_label(
            t,
            obs,
            d.player,
            vellum_engine::UnsignedNumber::to_u8_saturating(index),
        );
    }
    if matches!(
        d.prompt.purpose,
        vellum_engine::card::Purpose::Wish | vellum_engine::card::Purpose::Companion
    ) && let Opt::Number(index) = o
    {
        return t
            .sideboard_card::<L::Card>(
                d.player,
                vellum_engine::UnsignedNumber::to_u8_saturating(index),
            )
            .map(|card| t.def(card).name.to_owned());
    }
    if d.prompt.purpose == vellum_card::Purpose::Parity
        && let Opt::Number(n) = o
    {
        return Some(super::parity::label(
            t,
            obs,
            vellum_engine::UnsignedNumber::to_u8_saturating(n),
        ));
    }
    let (Some(kind), Opt::Number(n)) = (ChosenKind::of_purpose(d.prompt.purpose), o) else {
        return None;
    };
    ChosenValue::<L>::of_number(kind, vellum_engine::UnsignedNumber::to_u8_saturating(n))
        .map(|value| value.name(t))
}

#[allow(clippy::too_many_lines, reason = "one arm for each option")]
pub(super) fn candidate<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    o: Opt<L>,
) -> CandidateView {
    let id = |slot: L::Slot| ObjectId::of(slot);
    let named = |slot: L::Slot| card_arg(name(t, obs, slot));
    let (label, option) = match o {
        Opt::Pass => (Msg::prompt_pass(), Candidate::Pass),
        Opt::PlayLand(slot) => land::play(t, obs, slot, None),
        Opt::PlayLandFace { slot, face } => land::play(t, obs, slot, Some(face)),
        Opt::Play => (Msg::prompt_candidate_play(), Candidate::Play),
        Opt::Draw => (Msg::prompt_candidate_draw(), Candidate::Draw),
        Opt::Keep => (keep(obs), Candidate::Keep),
        Opt::Mulligan => (Msg::prompt_candidate_mulligan(), Candidate::Mulligan),
        Opt::FreeMulligan => (
            Msg::prompt_candidate_free_mulligan(),
            Candidate::FreeMulligan,
        ),
        Opt::Trigger(index) => trigger(t, obs, index),
        Opt::Yes => (Msg::prompt_candidate_yes(), Candidate::Yes),
        Opt::No => (Msg::prompt_candidate_no(), Candidate::No),
        Opt::Done => (Msg::prompt_done(), Candidate::Done),
        Opt::Attack { slot, band } => (
            attack_label(slot, band, named),
            Candidate::Attack { slot: id(slot) },
        ),
        Opt::AttackAll(slot) => (
            Msg::prompt_candidate_attack_with_every(named(slot)),
            Candidate::AttackAll { slot: id(slot) },
        ),
        Opt::Defender(None) => attack_defender(obs),
        Opt::AttackPlayer(player) => attack_player(obs, player),
        Opt::Defender(Some(slot)) => (
            Msg::prompt_candidate_attack(named(slot)),
            Candidate::Defender {
                planeswalker: Some(id(slot)),
            },
        ),
        Opt::Block(slot) => (
            Msg::prompt_candidate_block_with(named(slot)),
            Candidate::Block { slot: id(slot) },
        ),
        Opt::Lethal(slot) => (
            Msg::prompt_candidate_lethal(named(slot)),
            Candidate::Lethal { slot: id(slot) },
        ),
        Opt::Cast { slot, how } => cast_candidate(t, obs, slot, how.face(), how.costs(), None),
        Opt::Activate { slot, ability } => (
            activate_label(t, obs, slot, ability, named(slot)),
            activate(slot, ability),
        ),
        Opt::Mana { slot, color } => mana_candidate(t, obs, slot, color, named(slot)),
        Opt::ConvokeHybrid { slot, pair } => hybrid_convoke_candidate(id(slot), pair, named(slot)),
        Opt::Pool(color) => (
            Msg::prompt_candidate_spend(MANA_SYMBOLS[color.index()]),
            Candidate::Pool {
                color: color.into(),
            },
        ),
        Opt::PayLifeForMana { life, color } => (
            Msg::prompt_candidate_pay_life(Arg::Number(life.into())),
            Candidate::PayLifeForMana {
                life,
                color: color.into(),
            },
        ),
        Opt::Number(n) => (
            Msg::prompt_candidate_number(Arg::Number(vellum_engine::Number::to_i64(n))),
            Candidate::Number {
                n: vellum_engine::UnsignedNumber::to_u64(n),
            },
        ),
        Opt::Plan(index) => payment_plan(obs, index.into()),
        Opt::Player(p) => (
            if side(obs, p) == Side::YOU {
                Msg::prompt_candidate_you()
            } else {
                Msg::prompt_candidate_your_opponent()
            },
            Candidate::Player {
                player: side(obs, p),
            },
        ),
        Opt::Object(slot) => (
            card_label(name(t, obs, slot)),
            Candidate::Object { slot: id(slot) },
        ),
        Opt::Ability(place) => ability_candidate(t, obs, place.into()),
        Opt::TurnFaceUp(slot) => (
            Msg::prompt_candidate_turn_face_up(named(slot)),
            Candidate::TurnFaceUp { slot: id(slot) },
        ),
        Opt::Unlock { slot, door } => doors::unlock(id(slot), door.into()),
        Opt::Lock { slot, door } => doors::lock(id(slot), door.into(), named(slot)),
        Opt::Companion => companion(t, obs),
        Opt::CancelDelayed(at) => cancel_delayed(t, obs, at),
        Opt::EndEffect(at) => end_effect(t, obs, at),
        Opt::PlotTop(slot) => (
            Msg::prompt_candidate_plot(named(slot)),
            Candidate::PlotTop { slot: id(slot) },
        ),
    };
    CandidateView {
        label,
        option,
        payments: Vec::new(),
        blocks: Vec::new(),
        nth: ability_nth(t, obs, o),
        text: ability_text(t, obs, o),
        targets: Vec::new(),
    }
}

/// Keeping the hand, named by how many cards it keeps
/// ([CR 103.5](https://yawgatog.com/resources/magic-rules/#R1035)): a player who keeps "puts a
/// number of those cards equal to the number of times that player has taken a mulligan on the
/// bottom of their library", less the first mulligan in a multiplayer game (see CR 800.6).
/// The candidate to attack the defending player `player`, described by their side. The
/// protocol has no side for each of several opponents yet, so each of them is "the opponent".
/// The only defending player, whom the attackers attack: the viewer, if they are not the
/// attacking player (see [CR 802.2](https://yawgatog.com/resources/magic-rules/#R8022): "all the
/// attacking player’s opponents are defending players during the combat phase").
fn attack_defender<L: Layout>(obs: Observation<'_, L>) -> (Msg, Candidate) {
    let label = if obs.turn().active() == obs.viewer() {
        Msg::prompt_candidate_attack_opponent()
    } else {
        Msg::prompt_candidate_attack_you()
    };
    (label, Candidate::Defender { planeswalker: None })
}

fn attack_player<L: Layout>(
    obs: Observation<'_, L>,
    player: vellum_engine::ids::Seat,
) -> (Msg, Candidate) {
    let label = if side(obs, player) == Side::YOU {
        Msg::prompt_candidate_attack_you()
    } else {
        Msg::prompt_candidate_attack_opponent()
    };
    (label, Candidate::Defender { planeswalker: None })
}

fn keep<L: Layout>(obs: Observation<'_, L>) -> Msg {
    let you = obs.viewer();
    let hand = obs.zone(ZoneKey::Of(you, Zone::Hand)).count();
    let kept = hand.saturating_sub(obs.owed_to_bottom(you).into());
    Msg::prompt_candidate_keep(Arg::Number(kept.into()))
}

/// The special action that puts the active player's revealed companion into their hand.
fn companion<L: Layout>(t: &GameTable, obs: Observation<'_, L>) -> (Msg, Candidate) {
    let card = obs
        .shown()
        .companion(t, obs.turn().active())
        .map(|(_, card)| card);
    let named = card.map_or_else(
        || Msg::prompt_candidate_companion_unnamed().into(),
        |card| Arg::from(t.def(card).name),
    );
    (Msg::prompt_candidate_companion(named), Candidate::Companion)
}

fn attack_label<S: SlotId>(slot: S, band: Option<S>, name: impl Fn(S) -> Arg) -> Msg {
    match band {
        None => Msg::prompt_candidate_attack_with(name(slot)),
        Some(first) if first == slot => Msg::prompt_candidate_start_band(name(slot)),
        Some(first) => Msg::prompt_candidate_attack_in_band(name(slot), name(first)),
    }
}

/// The player turning a face-down permanent face up who can pay either its mana cost or its
/// morph cost (a manifested or cloaked card with morph) chooses which. Each button names its
/// way and the cost it pays.
fn payment_plan<L: Layout>(obs: Observation<'_, L>, index: u16) -> (Msg, Candidate) {
    let label = if let Pending::TurningFaceUp {
        cost,
        payment: FaceUpPayment::ChooseCost { morph },
        ..
    } = obs.shown().pending()
    {
        if index == 0 {
            Msg::prompt_candidate_pay_mana_cost(mana_text(cost.mana))
        } else {
            Msg::prompt_candidate_pay_morph_cost(mana_text(morph.mana))
        }
    } else {
        Msg::prompt_candidate_payment(Arg::Number(i64::from(index) + 1))
    };
    (label, Candidate::Plan { index })
}

/// The ability at `place` on the stack as a target, named by its source, as a stack item is
/// shown.
fn ability_candidate<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    place: u16,
) -> (Msg, Candidate) {
    let entry = obs.stack().get(usize::from(place));
    let label = if let Some((_, land)) = entry.and_then(|e| super::stack::earthbent_land(t, obs, e))
    {
        Msg::prompt_candidate_ability_of(card_arg(Some(land)))
    } else if let Some(source) = entry.and_then(StackEntry::source) {
        Msg::prompt_candidate_ability_of(card_arg(name(t, obs, source.slot)))
    } else {
        Msg::prompt_candidate_ability()
    };
    (label, Candidate::Ability { place })
}

fn hybrid_convoke_candidate(slot: ObjectId, pair: u8, name: Arg) -> (Msg, Candidate) {
    use vellum_engine::card::Hybrid;
    let cost = ManaCost {
        hybrid: Hybrid::NONE.with_count(Hybrid::pair(pair).expect("a hybrid convoke symbol"), 1),
        ..ManaCost::NONE
    };
    (
        Msg::prompt_candidate_tap_for(name, mana_text(cost)),
        Candidate::Object { slot },
    )
}

fn mana_candidate<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    color: ManaColor,
    name: Arg,
) -> (Msg, Candidate) {
    let ability = obs.card(slot).and_then(|card| {
        t.def(card)
            .face(obs.object(slot).face())
            .abilities
            .iter()
            .filter(|a| a.kind() == AbilityKind::Mana && a.produces().includes(color))
            .find(|a| a.cost().does(CostAction::Tap) || a.consumes_permanent())
    });
    let symbol =
        MANA_SYMBOLS[color.index()].repeat(ability.map_or(1, |a| a.produces().amount).into());
    let label = if ability.is_some_and(|a| a.cost().does(CostAction::Sacrifice)) {
        Msg::prompt_candidate_sacrifice_for(name, symbol)
    } else if ability.is_some_and(vellum_card::Ability::exiles_permanent) {
        Msg::prompt_candidate_exile_for(name, symbol)
    } else {
        Msg::prompt_candidate_tap_for(name, symbol)
    };
    (
        label,
        Candidate::Mana {
            slot: ObjectId::of(slot),
            color: color.into(),
        },
    )
}

/// [`CandidateView::nth`].
fn ability_nth<L: Layout>(t: &GameTable, obs: Observation<'_, L>, o: Opt<L>) -> Option<u8> {
    let (face, i) = match o {
        Opt::Activate {
            slot,
            ability: ObjectAbility::Own(i),
        } => (t.def(obs.card(slot)?).face(obs.object(slot).face()), i),
        Opt::Trigger(index) => {
            let trigger = obs.triggers()[Into::<usize>::into(index)];
            let Some(FaceAbility::Own(i)) = trigger.of.ability.face_ability() else {
                return None;
            };
            (t.def(trigger.of.card).face(trigger.of.face), i)
        }
        _ => return None,
    };
    Some(ability_order(face.abilities, i.get()).1)
}

/// The printed source of an ability the viewer knows. A grant names the granting
/// face, and a merged permanent exposes each card under it.
pub(super) fn face_ability<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    ability: ObjectAbility,
) -> Option<(L::Card, FaceIx, FaceAbility)> {
    Some(match ability {
        ObjectAbility::Own(i) => (
            obs.card(slot)?,
            obs.object(slot).face(),
            FaceAbility::Own(i),
        ),
        ObjectAbility::Granted(k) => {
            let grant = obs.granted_ability(slot, k)?;
            let (face, index) = grant.printed(t);
            (grant.card, face, FaceAbility::Grant(index))
        }
        ObjectAbility::Merged(place, i) => {
            let (card, face) = obs.text_values(slot)?.merged_face(place)?;
            (card, face, FaceAbility::Own(i))
        }
        ObjectAbility::CardGrant(k) => {
            let grant = obs.card(slot).and(obs.shown().card_grant(t, slot, k))?;
            let (face, index) = grant.printed(t);
            (grant.card, face, FaceAbility::Grant(index))
        }
        ObjectAbility::Lent(..) => {
            let (card, face, i, _) = obs.lent_ability(t, slot, ability)?;
            (card, face, i)
        }
    })
}

/// The candidate `o` of an offer to cast a card for as many counters of `kind` as its mana value, as
/// Amped Raptor makes: [`candidate`], with those counters in the label and costs of a cast.
pub(super) fn offered_for_counters<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    o: Opt<L>,
    kind: CounterKind,
) -> CandidateView {
    let mut view = candidate(t, obs, o);
    if let Opt::Cast { slot, how } = o {
        let (face, costs) = how.parts();
        (view.label, view.option) = cast_candidate(t, obs, slot, face, costs, Some(kind));
    }
    view
}

/// A candidate that casts face `face` of the card in `slot` paying the options in `costs`. With
/// `offered`, the resolving effect that offers it asks for as many counters of that kind as the
/// face's mana value, with X as 0 (CR 107.3b).
fn cast_candidate<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    slot: L::Slot,
    face: FaceIx,
    costs: Castings,
    offered: Option<CounterKind>,
) -> (Msg, Candidate) {
    let spell = card_arg(face_name(
        t,
        obs,
        slot,
        if face.is_face_down() {
            FaceIx::FRONT
        } else {
            face
        },
    ));
    let mut casting_costs = Vec::new();
    let mut pays_nothing_more = false;
    let options = if face.is_face_down() {
        casting_costs.push(super::costs::face_down_cost(t, obs, slot));
        Some(Msg::prompt_candidate_face_down())
    } else if let Some(card) = obs.card(slot) {
        let (cast_face, face) = (face, t.def(card).face(face));
        let granted = (costs.granted_keyed()).and_then(|number| t.keyed_grants().get(number));
        let offer = granted
            .filter(|grant| grant.is_free() || grant.pays_life_for_mana_value())
            .map(|grant| grant.option_on(face));
        let options = (costs.paid(face, t.keyed_grants())).filter(|&option| Some(option) != offer);
        let flashback = granted_flashback(t, obs, slot, face, costs);
        if let Some(cost) = flashback {
            casting_costs.push(CastingCost {
                kind: CastingName::Flashback,
                mana: mana_text(cost),
            });
        }
        let flashback = flashback.is_some();
        let options = options.map(|option| {
            let option = super::costs::priced_buyback(t, obs, slot, (cast_face, costs), option);
            let mut cost = option_cost(option, face);
            let total = super::costs::preview(t, obs, slot, (cast_face, costs), option);
            if let Some(mana) = &total {
                cost.mana.clone_from(mana);
            } else if let Some(cards) = super::costs::graveyard_cost_caption(t, obs, slot, option) {
                cost.mana = cards;
            }
            casting_costs.push(cost);
            (option, total)
        });
        let counters = offered.map(|kind| (kind, face.cost.mana_value()));
        if flashback {
            let flashback = Msg::prompt_candidate_with_flashback();
            // With conspire that a rule change gives the spell, as " with flashback with conspire".
            Some(match casting_options(options) {
                Some(others) => Msg::prompt_candidate_joined(flashback, others),
                None => flashback,
            })
        } else if let Some((kind, count)) = counters {
            let (cost, words) = for_counters(kind, count, casting_options(options));
            casting_costs.push(cost);
            Some(words)
        } else if granted.is_some_and(vellum_card::KeyedGrant::pays_life_for_mana_value) {
            let (cost, words) = for_life(face.cost.mana_value(), casting_options(options));
            casting_costs.push(cost);
            Some(words)
        } else if costs.is_free()
            && let Some(life) =
                vellum_engine::life_cost_for_mana(obs.shown(), t, obs.viewer(), slot, cast_face)
        {
            let (cost, words) = for_life(life, casting_options(options));
            casting_costs.push(cost);
            Some(words)
        } else if costs.is_free() || offer.is_some() {
            pays_nothing_more = !face.reads_mana_spent();
            let others = casting_options(options).unwrap_or_default();
            casting_costs.push(CastingCost {
                kind: CastingName::WithoutPaying,
                mana: String::new(),
            });
            Some(Msg::prompt_candidate_without_paying(others))
        } else {
            let words = casting_options(options);
            casting_costs.extend(super::costs::graveyard_life(t, obs, slot));
            words
        }
    } else {
        None
    };
    let label = match options {
        Some(options) => Msg::prompt_candidate_cast_with(spell, options),
        None => Msg::prompt_candidate_cast(spell),
    };
    (
        label,
        Candidate::Cast {
            slot: ObjectId::of(slot),
            face: face.get(),
            costs: costs.indices().map(CastingIx::get).collect(),
            casting_costs,
            total_mana: None,
            pays_nothing_more,
        },
    )
}

/// A mana cost in braces, X first, as Oracle text writes it: "{X}{2}{W}{W}", the card
/// renderer's form of it.
pub fn mana_text(cost: ManaCost) -> String {
    vellum_card_text::mana_text(cost)
}

/// Mana symbols by [`ManaColor`] index.
const MANA_SYMBOLS: [&str; 6] = ["{W}", "{U}", "{B}", "{R}", "{G}", "{C}"];
