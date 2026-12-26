//! The abilities each permanent was granted and their wording, checked against the static
//! abilities on the battlefield and the Effects store without using [`State::grant_rows`].
//!
//! Implements: none. Checks the layers' table of grants against a reference calculation.

use vellum_card::{Lends, LentFrom, Words, Zone};

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, Modification, ObjectAbility, Objects};
use crate::filter::Evaluate;
use crate::ids::{CardId, SlotId};
use crate::invariants::{At, Violation};
use crate::layout::{Layout, Queue};
use crate::state::{Characteristics, Flag, GrantRef, LayerChange, LinkKind, Permanents, State};
use crate::table::{Capability, GameTable};

use super::check;

/// The grants and wording each permanent has, against those [`reference_grants`] finds for it.
/// A removal makes the order of layer 6 matter, which a multiset does not see. Text changes
/// finish first (see [CR 613.1c]): "Layer 3: Text-changing effects are applied."
/// The check can therefore read the final words of each grantor.
///
/// [CR 613.1c]: https://yawgatog.com/resources/magic-rules/#R6131c
pub(super) fn check_grants<L: Layout>(s: &State<L>, t: &GameTable) -> Result<(), Violation> {
    if !t.can(Capability::Grants)
        || s.any_abilities_lost()
        || t.can(Capability::Merges)
        || t.can(Capability::GrantsLayerEffect)
    {
        return Ok(());
    }
    for &slot in s.battlefield() {
        let Some((mut expected, mut expected_lent)) = reference_grants(s, t, slot) else {
            continue;
        };
        let mut found = Vec::new();
        let mut found_lent: Vec<LentKey> = Vec::new();
        for (ability, _) in s.abilities(t, slot) {
            match ability {
                ObjectAbility::Granted(k) => {
                    if let Some(g) = s.granted_ability(slot, k) {
                        found.push((g, s.ability_words(t, slot, ability)));
                    }
                }
                ObjectAbility::Lent(..) => {
                    if let Some((card, face, index, _)) = s.lent_ability(t, slot, ability) {
                        found_lent.push((card.index(), face.get(), index.number()));
                    }
                }
                ObjectAbility::Own(_) | ObjectAbility::Merged(..) | ObjectAbility::CardGrant(_) => {
                }
            }
        }
        let grants_match = found.len() == expected.len()
            && found.iter().all(|grant| {
                if let Some(index) = expected.iter().position(|candidate| candidate == grant) {
                    expected.swap_remove(index);
                    true
                } else {
                    false
                }
            });
        check(
            grants_match,
            "granted abilities or their wording differ from the effects that grant them",
            Some(At::Slot(slot.index())),
        )?;
        vellum_kernel::sorting::sort(&mut expected_lent);
        vellum_kernel::sorting::sort(&mut found_lent);
        check(
            found_lent == expected_lent,
            "lent abilities differ from the static abilities that lend them",
            Some(At::Slot(slot.index())),
        )?;
    }
    Ok(())
}

/// One lent ability's identity: the index of the card that prints it, its face's index and the
/// ability's number on that face ([`vellum_card::FaceAbility::number`]).
type LentKey = (usize, u8, u8);

/// Identical grants can have different text when their sources have different wording.
type Grants<L> = Vec<(GrantRef<L>, Words)>;

/// The abilities that counters whose keyword is a triggered ability grant the object in `slot`,
/// one for each kind however many of them it has (see CR 122.1b).
fn granted_by_counters<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Grants<L> {
    (s.counters(slot).iter())
        .filter(|&(kind, n)| kind.grants_ability() && !vellum_kernel::Number::is_zero(n))
        .filter_map(|(kind, _)| Some((t.counter_grant(kind)?, Words::NONE)))
        .collect()
}

/// The abilities granted and lent to the permanent in `slot`, in no order: those the exceptions
/// of a copy effect give it, those of each static ability of a permanent on the battlefield that
/// affects it, those of each player's emblems, and those of each effect of a resolved spell or
/// ability on it. `None` where
/// the reference cannot say: a static ability with a condition, one that affects permanents
/// in a way it does not read, or one whose filter reads power, toughness or abilities, which
/// the layers read as layer 6 applies and not as they finally are.
#[allow(clippy::too_many_lines, reason = "one arm for each way to affect")]
fn reference_grants<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<(Grants<L>, Vec<LentKey>)> {
    let mut grants = granted_by_counters(s, t, slot);
    if s.object(slot).flags().has(Flag::Copy) {
        for grant in s.copy_grants(t, slot) {
            grants.push((grant, s.words_of(slot)));
        }
    }
    let mut lent: Vec<LentKey> = Vec::new();
    let late = Characteristics::PT
        .union(Characteristics::ADDS_ABILITIES)
        .union(Characteristics::REMOVES_ABILITIES);
    for &from in s.battlefield() {
        let (card, face) = s.definition(from).record(t);
        for (_, ability) in s.abilities(t, from) {
            let Some(spec) = (ability.layer()).filter(|_| {
                // One that works elsewhere does nothing on the battlefield (see CR 113.6b).
                ability.zones().contains(crate::state::Zone::Battlefield)
            }) else {
                continue;
            };
            let has_grant_or_lend = spec
                .modifications
                .iter()
                .any(|m| matches!(m, Modification::Grant(_) | Modification::Lend(_)));
            if !has_grant_or_lend {
                continue;
            }
            if spec.condition.is_some() {
                return None;
            }
            let you = s.controller(from);
            let words = s.words_of(from);
            let affects = match spec.affected {
                Objects::This => from == slot,
                Objects::AttachedTo => s.object(from).attached_to() == Some(slot),
                Objects::All { filter, .. } | Objects::Everywhere(filter) => {
                    if crate::continuous::layers::filter_reads(filter).intersects(late) {
                        return None;
                    }
                    filter.matches(s, t, slot, you, &words)
                }
                Objects::Other(&Objects::All { filter, .. }) => {
                    if crate::continuous::layers::filter_reads(filter).intersects(late) {
                        return None;
                    }
                    from != slot && filter.matches(s, t, slot, you, &words)
                }
                Objects::Target(_)
                | Objects::Those
                | Objects::Each
                | Objects::LastOfThose
                | Objects::Sacrificed
                | Objects::DestroyedBySpell
                | Objects::CounteredSources
                | Objects::Tapped
                | Objects::Milled
                | Objects::Discarded
                | Objects::ExiledThisWay
                | Objects::TriggeredOn
                | Objects::TriggeredOnIn(_)
                | Objects::TriggeringSpellTarget
                | Objects::ThisIn(_)
                | Objects::Granter
                | Objects::ExiledWithThis
                | Objects::ChosenPermanent
                | Objects::Pair
                | Objects::And(..)
                | Objects::LibraryTop { .. }
                | Objects::LibraryBottom { .. }
                | Objects::Matching(..)
                | Objects::ExceptThose(_)
                | Objects::ExceptThoseOf(..)
                | Objects::PutOntoBattlefieldWithThis
                | Objects::Convoked
                | Objects::WasAttachedToThis(_)
                | Objects::RevealedBy(_)
                | Objects::DrawnThisTurn(_)
                | Objects::Carried
                | Objects::CarriedYouControl
                | Objects::InZoneOf { .. }
                | Objects::CardsIn { .. }
                | Objects::Paid(_)
                | Objects::Other(_) => return None,
            };
            if affects {
                for &m in spec.modifications {
                    if let Modification::Grant(grant) = m {
                        grants.push((GrantRef::<L>::on_face(t, card, face, grant), words));
                    } else if let Modification::Lend(spec) = m {
                        collect_lent(s, t, from, you, &words, spec, &mut lent)?;
                    }
                }
            }
        }
    }
    if t.can(Capability::EmblemStatics) {
        granted_by_emblems(s, t, slot, &mut grants)?;
    }
    for (e, on, change) in s.layer_effects() {
        let LayerChange::Grant(grant, words) = change else {
            continue;
        };
        let affects = match on {
            Permanents::One(object) => object.slot == slot && s.is_current(object),
            Permanents::Set(set) => s.locked_in(set).contains(slot),
        };
        if affects {
            let grant = GrantRef {
                card: e.source,
                grant,
            };
            grants.push((grant, words));
        }
    }
    Some((grants, lent))
}

/// Appends each ability that the static abilities of the players' emblems grant the permanent in
/// `slot`, with "you" the emblem's holder (see [CR 114.4]): "Abilities of emblems function in the
/// command zone." No effect changes an emblem's text. `None` for a filter the reference cannot
/// read, as [`reference_grants`] says of a permanent's.
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
#[allow(
    clippy::disallowed_methods,
    reason = "an emblem has one face, which never changes"
)]
fn granted_by_emblems<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    grants: &mut Grants<L>,
) -> Option<()> {
    let late = Characteristics::PT
        .union(Characteristics::ADDS_ABILITIES)
        .union(Characteristics::REMOVES_ABILITIES);
    for holder in s.players().in_seat_order() {
        for &card in s.player(holder).emblems() {
            let def = t.def(card);
            for face in def.face_ixs() {
                for spec in (def.face(face).abilities.iter()).filter_map(Ability::layer) {
                    for &m in spec.modifications {
                        let Modification::Grant(grant) = m else {
                            continue;
                        };
                        let Objects::All { filter, .. } = spec.affected else {
                            return None;
                        };
                        if crate::continuous::layers::filter_reads(filter).intersects(late) {
                            return None;
                        }
                        if filter.matches(s, t, slot, holder, &Words::NONE) {
                            let grant = GrantRef::<L>::on_face(t, card, face, grant);
                            grants.push((grant, Words::NONE));
                        }
                    }
                }
            }
        }
    }
    Some(())
}

/// Appends each ability lent by `spec` from `from` to `out`.
fn collect_lent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    from: L::Slot,
    you: crate::ids::Seat,
    words: &vellum_card::Words,
    spec: &vellum_card::Lent,
    out: &mut Vec<LentKey>,
) -> Option<()> {
    if matches!(
        spec.from,
        LentFrom::Battlefield(_) | LentFrom::ChosenPermanent
    ) {
        return lent_by_permanents(s, t, from, you, words, (spec.from, spec.which), out);
    }
    let (pool, filter) = match spec.from {
        LentFrom::ExiledWithThis(f) => {
            let source = s.object_ref(from);
            let linked = s.linked(LinkKind::ExiledWith, source);
            let (card, _) = s.definition(from).record(t);
            (s.referred_to(t, card, linked), f)
        }
        LentFrom::Graveyards(f) => (s.in_zone(Zone::Graveyard), f),
        LentFrom::ChosenPermanent | LentFrom::Battlefield(_) => {
            unreachable!("permanents are read by the abilities they have")
        }
        LentFrom::LastChosen => (
            s.linked(LinkKind::LastChosen, s.object_ref(from)),
            vellum_card::Filter::Any,
        ),
        LentFrom::LibraryTop(f) => {
            let top = (s.library_cards_from_top(you).next())
                .filter(|&top| s.known_to_all(top) && !s.is_casting_from_library_of(you));
            (top.map_or(Bitboard::EMPTY, Bitboard::single), f)
        }
    };
    let matching = pool.filter(|c| filter.matches(s, t, c, you, words));
    let ordered = s.in_game_order(t, matching).ok()?;
    for &c in ordered.as_slice() {
        let (l_card, l_face) = s.definition(c).record(t);
        for (ability, a) in s.abilities(t, c) {
            let ObjectAbility::Own(i) = ability else {
                continue;
            };
            if is_lent(spec.which, a) {
                out.push((l_card.index(), l_face.get(), i.get()));
            }
        }
    }
    Some(())
}

/// Whether a lending effect of `which` gives `a`.
fn is_lent(which: Lends, a: &crate::card::Ability) -> bool {
    match which {
        Lends::NonloyaltyAnyColor => {
            matches!(a.kind(), AbilityKind::Activated | AbilityKind::Mana) && !a.is_loyalty()
        }
        Lends::ActivatedNonMana => a.kind() == AbilityKind::Activated,
        Lends::Activated | Lends::ActivatedOnceEachTurn | Lends::ActivatedAnyColor => {
            matches!(a.kind(), AbilityKind::Activated | AbilityKind::Mana)
        }
        Lends::ActivatedAndTriggered => matches!(
            a.kind(),
            AbilityKind::Activated | AbilityKind::Mana | AbilityKind::Triggered
        ),
        Lends::Triggered => a.kind() == AbilityKind::Triggered,
    }
}

/// Appends each ability that the permanents on the battlefield lend to `from`: the abilities of
/// its own and the granted ones that each has, and none that it was lent. `None` for a filter
/// that compares anything but the lender's name, in a list of filters, with another object.
fn lent_by_permanents<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    from: L::Slot,
    you: crate::ids::Seat,
    words: &vellum_card::Words,
    (source, which): (LentFrom, Lends),
    out: &mut Vec<LentKey>,
) -> Option<()> {
    use vellum_card::Filter;
    const NOT_ITS_NAME: Filter = Filter::Not(&Filter::SameNameAs(&Objects::This));
    let parts = match source {
        LentFrom::Battlefield(Filter::All(parts)) => parts,
        LentFrom::ChosenPermanent => &[],
        LentFrom::ExiledWithThis(_)
        | LentFrom::Graveyards(_)
        | LentFrom::Battlefield(_)
        | LentFrom::LibraryTop(_)
        | LentFrom::LastChosen => return None,
    };
    for &donor in s.battlefield() {
        if source == LentFrom::ChosenPermanent && !s.chosen_as_entered(from).contains(donor) {
            continue;
        }
        let accepted = parts.iter().all(|part| {
            if *part == NOT_ITS_NAME {
                s.permanent_name(t, donor).is_empty()
                    || s.permanent_name(t, donor) != s.permanent_name(t, from)
            } else {
                part.matches(s, t, donor, you, words)
            }
        });
        if !accepted {
            continue;
        }
        let (card, face) = s.definition(donor).record(t);
        for (ability, a) in s.abilities(t, donor) {
            if !is_lent(which, a) {
                continue;
            }
            match ability {
                ObjectAbility::Own(i) => out.push((card.index(), face.get(), i.get())),
                ObjectAbility::Granted(k) => {
                    let grant = s.granted_ability(donor, k)?;
                    let (face, index) = grant.printed(t);
                    let number = vellum_card::FaceAbility::Grant(index).number();
                    out.push((grant.card.index(), face.get(), number));
                }
                ObjectAbility::Merged(..)
                | ObjectAbility::Lent(..)
                | ObjectAbility::CardGrant(_) => {}
            }
        }
    }
    Some(())
}
