//! Witnesses for instructions that deal or prevent damage.

use std::cell::RefCell;

use vellum_card::{
    Ability, AbilityKind, Amount, CardDef, CounterKind, DamageInstruction, Effect, FaceIx, Filter,
    Keywords, ModeCount, Node, Objects, Players, PreventSide, Prevention, Recipients, Subject,
    TargetKind, TriggerEvent, TurnStep, Types,
};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick};
use vellum_scenario_types::ME;

use super::Witness;
use super::followed::{Followed, openings_with};
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN, partners};
use crate::derive::recipe::{Opening, source_name};
use crate::{CARDS, names};

/// `Effect::DealDamage` to a creature: player 1's 2/10 with no abilities, which survives up to
/// nine damage, so the damage marked on it, which the snapshot shows, is the amount dealt.
/// Every creature in the opening positions dies to two or three damage, and then a neighbour
/// that deals one more or one less ends the same.
pub(super) const LARGE_CREATURE: Witness = Witness {
    words: "with a creature of toughness 10",
    mine: &[],
    theirs: &[Permanent::new(names::INDOMITABLE_ANCIENTS)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// A 10/10 flying creature of player 1's (Wind Drake with eight +1/+1 counters) for damage
/// spells and abilities that target only creatures with flying: `INDOMITABLE_ANCIENTS` has no
/// flying, and the default flier dies to both `n` and `n - 1` damage.
const LARGE_FLIER: Witness = Witness {
    words: "with a flying creature of toughness 10",
    mine: &[],
    theirs: &[Permanent::new(names::WIND_DRAKE).counters(CounterKind::PlusOne, 8)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// A lifelink creature of player 1's (Child of Night with eight +1/+1 counters) for damage that
/// a spell or ability deals in several parts: were the targeted creature the source instead, its
/// controller would gain life.
pub(super) const LIFELINK_CREATURE: Witness = Witness {
    words: "with a lifelink creature of toughness 9",
    mine: &[],
    theirs: &[Permanent::new(names::CHILD_OF_NIGHT).counters(CounterKind::PlusOne, 8)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// A Wizard of player 0's, so that an amount read from their party is one rather than zero.
const PARTY_MEMBER: Witness = Witness {
    words: "with a party of one",
    mine: &[Permanent::new(names::FUGITIVE_WIZARD)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The witnesses of an [`DamageInstruction::DealDamageSplit`] of `parts`.
pub(super) fn split_witnesses(parts: &[(Recipients, Amount)]) -> Vec<&'static Witness> {
    let mut out = vec![&super::SHIELD_COUNTER, &LARGE_CREATURE, &LIFELINK_CREATURE];
    if (parts.iter()).any(|&(_, amount)| matches!(amount, Amount::Party(_))) {
        out.push(&PARTY_MEMBER);
    }
    let names_an_object_s_player = parts.iter().any(|&(to, _)| {
        matches!(
            to,
            Recipients::Players(Players::ControllerOf(_) | Players::OwnerOf(_))
        )
    });
    if names_an_object_s_player {
        out.push(&super::STOLEN);
    }
    out
}

/// Who `effect` has this object deal damage to, and how much: [`Effect::DealDamage`], and each
/// part of an [`DamageInstruction::DealDamageSplit`] from this object.
pub(super) fn dealt_by_this(effect: &Effect) -> impl Iterator<Item = (Recipients, Amount)> {
    let (one, parts): (_, &[(Recipients, Amount)]) = match *effect {
        Effect::DealDamage { to, amount } => (Some((to, amount)), &[]),
        Effect::Damage(DamageInstruction::DealDamageSplit {
            from: Objects::This,
            parts,
        }) => (None, parts),
        _ => (None, &[]),
    };
    one.into_iter().chain(parts.iter().copied())
}

/// Late damage witnesses appended in `followed` so earlier scenario numbers stay unchanged.
pub(super) fn late_damage_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let mut needs_flier = false;
    for ability in def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
    {
        let deals_damage = ability
            .data_effects()
            .any(|e| e.any(&|i| dealt_by_this(i).next().is_some()));
        if !deals_damage {
            continue;
        }
        for target in ability.targets() {
            target.filter.walk(&mut |node| {
                if let Node::Filter(Filter::Keywords(k)) = node
                    && k.contains(Keywords::FLYING)
                {
                    needs_flier = true;
                }
            });
        }
    }
    if needs_flier {
        vec![&LARGE_FLIER]
    } else {
        Vec::new()
    }
}

/// Gated damage openings appended in `effect_openings`:
/// 1) Cast an `Amount::X` damage spell with `X = 1` targeting a large creature so `only players`
///    and `Objects::This` recipients cannot hide behind `X = 0` or player-only branches.
/// 2) Deal 1 nonlethal damage with Cunning Sparkmage to a creature that triggers on being dealt
///    damage (`TriggerEvent::IsDealtDamage`).
pub(super) fn damage_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name != names::INDOMITABLE_ANCIENTS
        && def.front().abilities.iter().any(|a| {
            a.kind() == AbilityKind::Spell
                && !a.targets().is_empty()
                && a.data_effects().any(|e| {
                    e.any(&|i| {
                        matches!(
                            i,
                            Effect::DealDamage {
                                to: Recipients::Both(..) | Recipients::Permanents(_),
                                amount: Amount::X,
                            }
                        )
                    })
                })
        })
    {
        let mut opening = Opening::new(def, Place::Hand, "cast with X = 1 at a creature");
        opening.permanent(P1, names::INDOMITABLE_ANCIENTS);
        opening.admit(def, names::INDOMITABLE_ANCIENTS);
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        opening.stimuli.push(Stimulus::Aim(ME.x(1)));
        opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    if def.name != names::CUNNING_SPARKMAGE {
        for place in Place::of(def) {
            let Place::Battlefield(ix) = place else {
                continue;
            };
            let face = def.face(ix);
            if !face.types.contains(Types::CREATURE) {
                continue;
            }
            let wants_damage = face.abilities.iter().any(|a| {
                a.trigger().is_some_and(|t| {
                    !t.delayed
                        && matches!(t.subject, Subject::This)
                        && matches!(
                            t.event,
                            TriggerEvent::IsDealtDamage { .. }
                                | TriggerEvent::IsDealtDamageAtLeast(_)
                        )
                })
            });
            if !wants_damage {
                continue;
            }
            let source = source_name(def, place);
            let mut opening = Opening::new(def, place, "deal 1 nonlethal damage to this creature");
            opening.permanent(P0, names::CUNNING_SPARKMAGE);
            opening.admit(def, names::CUNNING_SPARKMAGE);
            opening.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                names::CUNNING_SPARKMAGE,
                0,
            )));
            opening.aim(P0, source);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
    high_prevention_openings(def, out);
}

/// For spells or activated abilities that prevent `Next(n)` damage (`n >= 2`) to a creature
/// or any target (such as Kei Takahashi or Master Healer), cast Incinerating Blast (6 damage)
/// at Indomitable Ancients (2/10) after applying the shield so `Next(n)`, `Next(n + 1)` and
/// `NextTime` leave distinct marked damage.
fn high_prevention_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::INCINERATING_BLAST || def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    let prevents_high_permanent = |ability: &vellum_card::Ability| {
        ability.data_effects().any(|e| {
            e.any(&|i| {
                matches!(
                    *i,
                    Effect::Damage(DamageInstruction::PreventDamage {
                        prevention: Prevention::Next(n),
                        to: Recipients::Permanents(_) | Recipients::Both(..),
                        side,
                        ..
                    }) if n >= 2 && side != PreventSide::By
                )
            })
        })
    };
    let mut emit = |place: Place, label: String, action: Action, targeted: bool| {
        let mut opening = Opening::new(def, place, format!("{label} then deal 6 damage"));
        for _ in 0..5 {
            opening.permanent(P0, names::MOUNTAIN);
        }
        opening.permanent(P1, names::INDOMITABLE_ANCIENTS);
        opening.admit(def, names::INDOMITABLE_ANCIENTS);
        opening.stimuli.push(Stimulus::Try(action));
        if targeted {
            opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        }
        opening.cast(def, P0, names::INCINERATING_BLAST);
        opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    };
    if let Some(spell) = def.front().spell_ability()
        && prevents_high_permanent(spell)
    {
        emit(
            Place::Hand,
            "cast".to_owned(),
            Action::cast(P0, def.name),
            !spell.targets().is_empty(),
        );
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !prevents_high_permanent(ability) {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            emit(
                place,
                format!("activate {index}"),
                Action::activate(P0, source, index),
                !ability.targets().is_empty(),
            );
        }
    }
}

#[derive(Clone, Copy)]
struct RecipientBoundary {
    filter: Filter,
    amount: u8,
    target_index: Option<usize>,
    minus_one: bool,
    mode: Option<(usize, ModeCount)>,
    has_sac_artifact: bool,
}

fn collect_boundaries(
    effect: &Effect,
    targets: &[vellum_card::TargetSpec],
    mode: Option<(usize, ModeCount)>,
    has_sac_artifact: bool,
    out: &mut Vec<RecipientBoundary>,
) {
    let found = RefCell::new(Vec::new());
    effect.any(&|e| {
        let mut recipients = Vec::new();
        if let Effect::AddCounters {
            objects,
            kind: CounterKind::MinusOne,
            count: Amount::Fixed(n),
        } = *e
        {
            recipients.push((objects, n, true));
        }
        for dealt in dealt_by_this(e) {
            if let (
                Recipients::Permanents(objects) | Recipients::Both(_, objects),
                Amount::Fixed(n),
            ) = dealt
            {
                recipients.push((objects, n, false));
            }
        }
        for (objects, amount, minus_one) in recipients {
            if amount == 0 {
                continue;
            }
            match objects {
                Objects::Target(idx) => {
                    if let Some(spec) = targets.get(idx.index())
                        && matches!(
                            spec.kind,
                            TargetKind::Permanent
                                | TargetKind::SpellOrPermanent
                                | TargetKind::PermanentOrPlayer
                        )
                    {
                        found.borrow_mut().push(RecipientBoundary {
                            filter: spec.filter,
                            amount,
                            target_index: Some(idx.index()),
                            minus_one,
                            mode,
                            has_sac_artifact,
                        });
                    }
                }
                Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                } => {
                    found.borrow_mut().push(RecipientBoundary {
                        filter,
                        amount,
                        target_index: None,
                        minus_one,
                        mode,
                        has_sac_artifact,
                    });
                }
                _ => {}
            }
        }
        false
    });
    out.extend(found.into_inner());
}

fn ability_boundaries(ability: &Ability) -> Vec<RecipientBoundary> {
    let mut out = Vec::new();
    let has_sac_artifact = ability.data_effects().any(|e| {
        e.any(&|i| {
            matches!(i, Effect::SacrificeChosen { filter, .. } if {
                let mut art = false;
                filter.walk(&mut |n| {
                    if let Node::Filter(Filter::Types(t)) = n && t.contains(Types::ARTIFACT) {
                        art = true;
                    }
                });
                art
            })
        })
    });
    if let Some(modal) = ability.modes() {
        for (i, mode) in modal.modes.iter().enumerate() {
            collect_boundaries(
                mode.effect,
                mode.targets,
                Some((i, modal.choose)),
                has_sac_artifact,
                &mut out,
            );
        }
    } else {
        for effect in ability.data_effects() {
            collect_boundaries(effect, ability.targets(), None, has_sac_artifact, &mut out);
        }
    }
    out
}

fn filter_has_blocking(filter: Filter) -> bool {
    let mut blocking = false;
    filter.walk(&mut |node| {
        if matches!(
            node,
            Node::Filter(Filter::Blocking | Filter::InCombatWith(..))
        ) {
            blocking = true;
        }
    });
    blocking
}

fn ancients_matches(filter: Filter) -> bool {
    let Some(ancients) = CARDS.get(names::INDOMITABLE_ANCIENTS) else {
        return false;
    };
    partners::matches(filter, P1, &|part| {
        partners::printed(
            part,
            Permanent::new(names::INDOMITABLE_ANCIENTS),
            ancients.front(),
            Zone::Battlefield,
        )
    }) == Some(true)
}

pub(super) fn pick_surviving_recipient(
    def: &CardDef,
    filter: Filter,
    amount: u8,
    used: &impl Fn(&str) -> bool,
) -> Option<(vellum_card::Seat, Permanent)> {
    let (seat, perm) = if def.name != names::INDOMITABLE_ANCIENTS
        && !used(names::INDOMITABLE_ANCIENTS)
        && ancients_matches(filter)
    {
        (P1, Permanent::new(names::INDOMITABLE_ANCIENTS))
    } else {
        partners::candidate(def, filter, used)?
    };
    Some((seat, toughened(perm, amount)))
}

/// `perm` with the +1/+1 counters it needs to survive one more damage than `amount`.
pub(super) fn toughened(mut perm: Permanent, amount: u8) -> Permanent {
    let min_toughness = i32::from(amount) + 2;
    let face = CARDS.get(perm.card).map(vellum_card::CardDef::front);
    // A planeswalker has no toughness, and the counters a setup gives a permanent replace
    // the loyalty it would enter with, so +1/+1 counters would leave it none.
    if face.is_some_and(|f| f.toughness.is_none() && f.loyalty.is_some()) {
        return perm;
    }
    let base_toughness = face.and_then(|f| f.toughness).map_or(0, i32::from);
    if base_toughness < min_toughness {
        let extra = u8::try_from(min_toughness - base_toughness).unwrap_or(20);
        perm = perm.counters(CounterKind::PlusOne, extra);
    }
    perm
}

pub(super) fn add_permanent(
    opening: &mut Opening,
    def: &CardDef,
    seat: vellum_card::Seat,
    perm: Permanent,
) {
    let setup = &mut opening.start.setup.players[seat.index()];
    setup.permanents = Vec::leak([setup.permanents, &[perm]].concat());
    opening.admit(def, perm.card);
}

fn blocking_damage_opening(
    def: &'static CardDef,
    place: Place,
    face_ix: FaceIx,
    index: usize,
    ability: &Ability,
    amount: u8,
) -> Option<Opening> {
    if def.name == names::INDOMITABLE_ANCIENTS {
        return None;
    }
    let mut blocker = Permanent::new(names::INDOMITABLE_ANCIENTS);
    if amount >= 9 {
        blocker = blocker.counters(CounterKind::PlusOne, amount - 7);
    }
    let mut opening = Opening::new(
        def,
        place,
        format!("deal {amount} to a surviving blocking creature"),
    );
    add_permanent(&mut opening, def, P1, blocker);
    if place == Place::Hand || !def.face(face_ix).types.contains(Types::CREATURE) {
        opening.permanent(P0, names::GRIZZLY_BEARS);
        opening.admit(def, names::GRIZZLY_BEARS);
    }
    opening
        .stimuli
        .push(Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers));
    match place {
        Place::Hand if ability.kind() == AbilityKind::Spell => {
            opening
                .stimuli
                .push(Stimulus::Try(Action::cast_face(P0, def.name, face_ix)));
        }
        Place::Battlefield(_) if ability.kind() == AbilityKind::Activated => {
            let ix = u8::try_from(index).ok()?;
            let source = source_name(def, place);
            opening
                .stimuli
                .push(Stimulus::Try(Action::activate(P0, source, ix)));
        }
        _ => return None,
    }
    opening.aim(P0, names::INDOMITABLE_ANCIENTS);
    opening.stimuli.push(Stimulus::Keep);
    Some(opening)
}

fn push_damage_trigger(
    def: &'static CardDef,
    place: Place,
    face_ix: FaceIx,
    index: usize,
    ability: &Ability,
    recipient: (vellum_card::Seat, Permanent),
    opening: &mut Opening,
) -> bool {
    let (seat, perm) = recipient;
    match place {
        Place::Hand => {
            if ability.kind() == AbilityKind::Spell {
                opening
                    .stimuli
                    .push(Stimulus::Try(Action::cast_face(P0, def.name, face_ix)));
                true
            } else if ability.trigger().is_some_and(|t| {
                matches!(t.subject, Subject::This | Subject::ThisOr(_))
                    && matches!(t.event, TriggerEvent::Enters)
            }) {
                opening
                    .stimuli
                    .push(Stimulus::Try(Action::cast(P0, def.name)));
                true
            } else {
                false
            }
        }
        Place::Battlefield(_) => {
            let source = source_name(def, place);
            if ability.kind() == AbilityKind::Activated
                && let Ok(ix) = u8::try_from(index)
            {
                opening
                    .stimuli
                    .push(Stimulus::Try(Action::activate(P0, source, ix)));
                true
            } else if ability.trigger().is_some_and(|t| {
                matches!(t.subject, Subject::This)
                    && matches!(t.event, TriggerEvent::Dies | TriggerEvent::Leaves)
            }) {
                opening.permanent(P0, names::PLAINS);
                opening.permanent(P0, names::PLAINS);
                opening.cast(def, P0, names::GET_LOST);
                opening.aim(P0, source);
                true
            } else if ability
                .trigger()
                .is_some_and(|t| matches!(t.event, TriggerEvent::Step(TurnStep::Upkeep)))
            {
                opening
                    .stimuli
                    .push(Stimulus::PassUntil(TURN + 2, TurnStep::Upkeep));
                true
            } else if ability.trigger().is_some_and(|t| {
                matches!(t.subject, Subject::This)
                    && matches!(t.event, TriggerEvent::DealsDamage { .. })
            }) {
                opening.start.setup.players[P1.index()].permanents = if seat == P1 {
                    Vec::leak(vec![perm.tapped()])
                } else {
                    &[]
                };
                opening.stimuli.push(Stimulus::AttackThrough(TURN));
                true
            } else if ability
                .trigger()
                .is_some_and(|t| t.event == TriggerEvent::Cycles)
                && def.name != names::LONELY_SANDBAR
            {
                opening.hand(P0, names::LONELY_SANDBAR);
                opening.admit(def, names::LONELY_SANDBAR);
                opening.stimuli.push(Stimulus::Try(Action::activate(
                    P0,
                    names::LONELY_SANDBAR,
                    2,
                )));
                true
            } else {
                false
            }
        }
        _ => false,
    }
}

/// Add openings with a creature matching the damage or `-1/-1` counter recipient filter and
/// boosted to toughness `amount + 2`, so `amount - 1`, `amount`, and `amount + 1` all leave the
/// creature alive with distinct marked damage or counter totals under `Seen::ByOracles`.
pub(in crate::derive) fn observable_amount_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        let faces: Vec<FaceIx> = match place {
            Place::Hand if def.faces.len() >= 2 => vec![FaceIx::FRONT, FaceIx::BACK],
            Place::Hand => vec![FaceIx::FRONT],
            Place::Battlefield(ix) => vec![ix],
            _ => continue,
        };
        for face_ix in faces {
            for (index, ability) in def.face(face_ix).abilities.iter().enumerate() {
                for b in ability_boundaries(ability) {
                    if b.target_index.is_some() && filter_has_blocking(b.filter) {
                        if let Some(opening) =
                            blocking_damage_opening(def, place, face_ix, index, ability, b.amount)
                        {
                            out.push(opening);
                        }
                        continue;
                    }
                    let mut opening = Opening::new(def, place, String::new());
                    let existing: Vec<&'static str> = opening
                        .start
                        .setup
                        .players
                        .iter()
                        .flat_map(|p| p.permanents.iter().map(|perm| perm.card))
                        .collect();
                    let Some((seat, perm)) =
                        pick_surviving_recipient(def, b.filter, b.amount, &|name| {
                            existing.contains(&name)
                        })
                    else {
                        continue;
                    };
                    let needs_new = b.minus_one
                        || b.amount >= 9
                        || b.mode.is_some()
                        || b.target_index.is_none()
                        || face_ix != FaceIx::FRONT
                        || seat == P0
                        || perm.tapped
                        || perm.card != names::INDOMITABLE_ANCIENTS
                        || b.has_sac_artifact
                        || ability.kind() == AbilityKind::Triggered;
                    if !needs_new {
                        continue;
                    }
                    opening.label = format!(
                        "observable {} {} on {}",
                        b.amount,
                        if b.minus_one { "-1/-1" } else { "damage" },
                        perm.card
                    );
                    add_permanent(&mut opening, def, seat, perm);
                    if b.has_sac_artifact {
                        opening.permanent(P0, crate::props::ARTIFACT.card);
                    }
                    if !push_damage_trigger(
                        def,
                        place,
                        face_ix,
                        index,
                        ability,
                        (seat, perm),
                        &mut opening,
                    ) {
                        continue;
                    }
                    if let Some((mode_idx, choose)) = b.mode {
                        opening.stimuli.push(Stimulus::Aim(
                            ME.answers(DecisionKind::Mode, Pick::Number { n: mode_idx as u64 }),
                        ));
                        if choose.min == 1 && choose.max > 1 {
                            opening
                                .stimuli
                                .push(Stimulus::Aim(ME.answers(DecisionKind::Mode, Pick::Done)));
                        }
                    }
                    if b.target_index == Some(0) {
                        opening.aim(P0, perm.card);
                    }
                    opening.stimuli.push(Stimulus::Keep);
                    out.push(opening);
                }
            }
        }
    }
}

/// A shield against damage to a player shows nothing until damage comes. Player 0 casts
/// Flame Rift ("deals 4 damage to each player") once the shield is up, so each life total
/// shows how much was prevented and for whom: a shield moved to the other player, one that
/// prevents all of the damage or one more or less of it, or one that no longer covers
/// players, each leaves different totals.
const DAMAGE_EACH_PLAYER: Witness = Witness {
    words: "then deal 4 damage to each player",
    mine: &[
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
    ],
    theirs: &[],
    hand: &[names::FLAME_RIFT],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// As [`DAMAGE_EACH_PLAYER`] for a shield on a permanent: player 0 casts Pyroclasm ("deals 2
/// damage to each creature"), and the damage marked on each creature that survives it, which
/// the snapshot shows, is what the shield let through. Player 1's 2/10 survives two damage,
/// so a shield on it that prevents one more or one less still shows.
const DAMAGE_EACH_CREATURE: Witness = Witness {
    words: "then deal 2 damage to each creature",
    mine: &[
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
    ],
    theirs: &[Permanent::new(names::INDOMITABLE_ANCIENTS)],
    hand: &[names::PYROCLASM],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The positions from which each spell or activated ability of `def` that prevents damage to
/// a player or a permanent is played again and followed by damage to every recipient of that
/// class: [`DAMAGE_EACH_PLAYER`] when the shield may cover a player, [`DAMAGE_EACH_CREATURE`]
/// when it may cover a permanent. A shield only on what a permanent deals is left out, since
/// neither spell's damage comes from a permanent.
pub(super) fn prevention_followed(def: &CardDef) -> Vec<Followed> {
    let shields = |players: bool| {
        move |effect: &Effect| match *effect {
            Effect::Damage(DamageInstruction::PreventDamage { to, side, .. })
                if side != PreventSide::By =>
            {
                match to {
                    Recipients::Players(_) | Recipients::PlayersWho(..) => players,
                    Recipients::Permanents(_) => !players,
                    Recipients::Both(..)
                    | Recipients::AttackedBy(_)
                    | Recipients::RandomOpponent
                    | Recipients::TargetAndCreatures(_) => true,
                }
            }
            _ => false,
        }
    };
    let mut out = Vec::new();
    for (players, witness, spell) in [
        (true, &DAMAGE_EACH_PLAYER, names::FLAME_RIFT),
        (false, &DAMAGE_EACH_CREATURE, names::PYROCLASM),
    ] {
        let only = openings_with(def, &shields(players));
        if !only.is_empty() {
            out.push(Followed {
                witness,
                only: Some(only),
                then: Some(ME.casts(spell)),
            });
        }
    }
    out
}
