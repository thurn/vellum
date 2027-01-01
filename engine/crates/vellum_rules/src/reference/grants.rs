//! The abilities each permanent was granted and their wording, checked against the static
//! abilities on the battlefield and the Effects store without using [`State::grant_rows`].
//!
//! Implements: none. Checks the layers' table of grants against a reference calculation.

use vellum_card::{ChosenKind, FaceIx, GrantIx, LayerSpec, Words};
use vellum_kernel::effects::Resolved;
use vellum_kernel::static_ability::attached_to_a;

use crate::card::{Ability, Modification, ObjectAbility, Objects};
use crate::filter::{Evaluate, Filter};
use crate::ids::{Seat, SlotId};
use crate::invariants::{At, Violation};
use crate::layout::Layout;
use crate::state::{Characteristics, GrantRef, LayerChange, Permanents, State};
use crate::table::{Capability, GameTable};

use super::{check, lending};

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
    lending::check_loans(s, t)?;
    for &slot in s.battlefield() {
        let Some(mut expected) = reference_grants(s, t, slot) else {
            continue;
        };
        let mut found = Vec::new();
        for (ability, _) in s.abilities(t, slot) {
            if let ObjectAbility::Granted(k) = ability
                && let Some(g) = s.granted_ability(slot, k)
            {
                found.push((g, s.ability_words(t, slot, ability)));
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
    }
    Ok(())
}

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

/// Adds the abilities that cards in exile give the permanent in `slot`: those encoded on it, and
/// those that an ability exiled for its combat damage.
fn granted_by_cards_in_exile<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    grants: &mut Grants<L>,
) {
    if t.can(Capability::HasCipher)
        && let Some(cipher) = t.cipher_card()
    {
        for (_, host, _) in s.encoded() {
            if host == slot {
                grants.push((
                    GrantRef::<L>::on_face(t, cipher, FaceIx::FRONT, GrantIx::new(0)),
                    Words::NONE,
                ));
            }
        }
    }
    if t.can(Capability::ExilesLinkedGrant)
        && let Some(granted) = t.exiled_combat_cast_card()
    {
        for (_, host, _) in s.exiled_combat_casts() {
            if host == slot {
                grants.push((
                    GrantRef::<L>::on_face(t, granted, FaceIx::FRONT, GrantIx::new(0)),
                    Words::NONE,
                ));
            }
        }
    }
}

/// The abilities granted to the permanent in `slot`, in no order: those the exceptions
/// of a copy effect give it, those of each static ability of a permanent on the battlefield that
/// affects it, those of each player's emblems, those of the cards in graveyards whose abilities
/// work there, and those of each effect of a resolved spell or ability on it. `None` where
/// the reference cannot say: a static ability with a condition, one that affects permanents
/// in a way it does not read, or one whose filter reads power, toughness or abilities, which
/// the layers read as layer 6 applies and not as they finally are.
fn reference_grants<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<Grants<L>> {
    let mut grants = granted_by_counters(s, t, slot);
    granted_by_cards_in_exile(s, t, slot, &mut grants);
    for grant in s.sticker_grants(t, slot) {
        grants.push((grant, Words::NONE));
    }
    if s.has_text_beyond_face(slot) {
        for grant in s.copy_grants(t, slot) {
            grants.push((grant, s.words_of(slot)));
        }
    }
    let mut all: Vec<L::Slot> = s.battlefield().to_vec();
    for player in s.players().in_seat_order() {
        all.extend(s.graveyard(player));
    }
    for &from in s.battlefield() {
        let (card, face) = s.definition(from).record(t);
        for (_, ability) in s.abilities(t, from) {
            let Some(spec) = (ability.layer()).filter(|_| {
                // One that works elsewhere does nothing on the battlefield (see CR 113.6b).
                ability.zones().contains(crate::state::Zone::Battlefield)
            }) else {
                continue;
            };
            let grants_any = spec.modifications.iter().any(|m| {
                matches!(
                    m,
                    Modification::Grant(_)
                        | Modification::StickerAbilities(_)
                        | Modification::Chosen {
                            kind: ChosenKind::LandType,
                            ..
                        }
                )
            });
            if !grants_any {
                continue;
            }
            let words = s.words_of(from);
            if affects(s, t, from, spec, slot)? {
                for &m in spec.modifications {
                    if let Modification::Grant(grant) = m {
                        grants.push((GrantRef::<L>::on_face(t, card, face, grant), words));
                    } else if let Modification::StickerAbilities(on) = m {
                        for &bearer in all.iter().filter(|&&bearer| bears(s, on, from, bearer)) {
                            let given = s.sticker_grants(t, bearer).into_iter();
                            grants.extend(given.map(|grant| (grant, Words::NONE)));
                        }
                    } else if let Modification::Chosen {
                        kind: kind @ ChosenKind::LandType,
                        ..
                    } = m
                        && let Some(chosen) = s.chosen_of(from, kind)
                        && let Ok(Resolved::Apply(LayerChange::Grant(grant, words))) =
                            LayerChange::resolve(m, t, s.controller(from), &words, &|_| {
                                Some(chosen)
                            })
                    {
                        grants.push((GrantRef::<L>::on_face(t, card, face, grant), words));
                    }
                }
            }
        }
    }
    if t.can(Capability::EmblemStatics) {
        granted_by_emblems(s, t, slot, &mut grants)?;
    }
    if t.can(Capability::GraveyardStatics) {
        for you in s.players().in_seat_order() {
            for &from in s.graveyard(you) {
                let works = vellum_kernel::elsewhere::in_graveyard;
                granted_from_elsewhere(s, t, slot, (you, from, works), &mut grants)?;
            }
        }
    }
    if t.can(Capability::SpellStatics) {
        let spells = s.in_zone(crate::state::Zone::Stack);
        for from in s.unstacked(spells).sorted(|slot| slot) {
            let you = s.controller_or_owner(from)?;
            let works = vellum_kernel::elsewhere::on_the_stack_of_permanents;
            granted_from_elsewhere(s, t, slot, (you, from, works), &mut grants)?;
        }
    }
    for (e, on, change) in s.layer_effects() {
        let (LayerChange::Grant(grant, words) | LayerChange::GrantAbout { grant, words, .. }) =
            change
        else {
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
    Some(grants)
}

/// Whether the permanent or the card in a graveyard in `bearer` is among the objects `on` of a
/// [`Modification::StickerAbilities`] of the permanent in `from`.
fn bears<L: Layout>(s: &State<L>, on: &Objects, from: L::Slot, bearer: L::Slot) -> bool {
    if let Objects::Other(on) = on {
        bearer != from && bears(s, on, from, bearer)
    } else if let Objects::And(one, other) = on {
        bears(s, one, from, bearer) || bears(s, other, from, bearer)
    } else if let Objects::All { zone, .. } = on {
        let object = s.object(bearer);
        object.zone() == *zone && object.owner() == Some(s.controller(from))
    } else {
        bearer == from
    }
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

/// The continuous effect of a static ability that works in one zone other than the battlefield.
type EffectThere = fn(&Ability) -> Option<&'static LayerSpec>;

/// Appends each ability that the card in `from`, in the graveyard of `you` or a spell they control,
/// grants the permanent in `slot` by the static abilities that `there` finds working there (see
/// CR 113.6b). `None` for a condition or a filter the reference
/// cannot read, as [`reference_grants`] says of a permanent's.
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a graveyard, or a spell, has the abilities of its face there"
)]
fn granted_from_elsewhere<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (you, from, there): (Seat, L::Slot, EffectThere),
    grants: &mut Grants<L>,
) -> Option<()> {
    let late = Characteristics::PT
        .union(Characteristics::ADDS_ABILITIES)
        .union(Characteristics::REMOVES_ABILITIES);
    let definition = s.definition(from);
    let (card, face) = definition.record(t);
    for spec in definition.face(t).abilities.iter().filter_map(there) {
        for &m in spec.modifications {
            let Modification::Grant(grant) = m else {
                continue;
            };
            let (Objects::All { filter, .. }, None) = (spec.affected, spec.condition) else {
                return None;
            };
            if crate::continuous::layers::filter_reads(filter).intersects(late) {
                return None;
            }
            let words = s.words_of(from);
            if filter.matches(s, t, slot, you, &words) {
                grants.push((GrantRef::<L>::on_face(t, card, face, grant), words));
            }
        }
    }
    Some(())
}

/// Whether `spec`, the effect of a static ability of the permanent in `from`, affects the
/// permanent in `slot`. `None` where the reference cannot say, as [`reference_grants`] says.
pub(super) fn affects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    from: L::Slot,
    spec: &LayerSpec,
    slot: L::Slot,
) -> Option<bool> {
    if spec.condition.is_some() {
        return None;
    }
    let words = s.words_of(from);
    let late = Characteristics::PT
        .union(Characteristics::ADDS_ABILITIES)
        .union(Characteristics::REMOVES_ABILITIES);
    Some(match spec.affected {
        Objects::This => from == slot,
        Objects::AttachedTo => s.object(from).attached_to() == Some(slot),
        Objects::All { filter, .. } | Objects::Everywhere(filter) => {
            if crate::continuous::layers::filter_reads(filter).intersects(late) {
                return None;
            }
            passes(s, t, filter, from, slot, &words)
        }
        Objects::Other(&Objects::All { filter, .. }) => {
            if crate::continuous::layers::filter_reads(filter).intersects(late) {
                return None;
            }
            from != slot && passes(s, t, filter, from, slot, &words)
        }
        Objects::Target(_)
        | Objects::Those
        | Objects::VoteLeaders
        | Objects::Each
        | Objects::LastOfThose
        | Objects::GotCounters
        | Objects::LookedAt
        | Objects::Sacrificed
        | Objects::DestroyedBySpell
        | Objects::CounteredSources
        | Objects::SourcesToCounter
        | Objects::Tapped
        | Objects::Milled
        | Objects::Discarded
        | Objects::DiscardedBy(_)
        | Objects::MovedForPlayer(_)
        | Objects::ExiledThisWay
        | Objects::ExiledForThisCost
        | Objects::CreatedThisWay
        | Objects::PutIntoGraveyardThisWay
        | Objects::TriggeredOn
        | Objects::TriggeredOnIn(_)
        | Objects::TriggeringSpellTarget
        | Objects::TriggeredDealer
        | Objects::ThisIn(_)
        | Objects::Granter
        | Objects::Creator
        | Objects::AttachedToOf(_)
        | Objects::ExiledWithThis
        | Objects::LastExiledCreatureWithThis
        | Objects::ChosenPermanent
        | Objects::Pair
        | Objects::And(..)
        | Objects::LibraryTop { .. }
        | Objects::LibraryBottom { .. }
        | Objects::AllButLibraryBottom { .. }
        | Objects::TopOfYourGraveyard(_)
        | Objects::GraveyardTop { .. }
        | Objects::GraveyardBottom(_)
        | Objects::Matching(..)
        | Objects::ExceptThose(_)
        | Objects::BandedWith(_)
        | Objects::BlockedEarlierBy(_)
        | Objects::BlockedThisTurnBy(_)
        | Objects::BlockedOrWasBlockedByThisTurn(_)
        | Objects::ExceptThoseOf(..)
        | Objects::PutOntoBattlefieldWithThis
        | Objects::AssimilatedWithThis
        | Objects::DiedThisTurnDamagedByThis
        | Objects::NotedByThisStill(_)
        | Objects::Convoked
        | Objects::WasAttachedToThis(_)
        | Objects::WasAttachedToTarget(..)
        | Objects::HostOfTarget(_)
        | Objects::OtherExiledWithThis
        | Objects::RevealedBy(_)
        | Objects::RevealedAsNamed
        | Objects::DrawnThisTurn(_)
        | Objects::Carried
        | Objects::CarriedPart(_)
        | Objects::CarriedYouControl
        | Objects::InZoneOf { .. }
        | Objects::CardsIn { .. }
        | Objects::Paid(_)
        | Objects::Other(_) => return None,
    })
}

/// Whether the permanent in `slot` passes `filter` of a static ability of the permanent in
/// `from`. A filter read by itself knows no source, so the parts that name "this" are read
/// here: "Creatures other than this one" leaves out its source (see CR 109.5).
pub(super) fn passes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    from: L::Slot,
    slot: L::Slot,
    words: &Words,
) -> bool {
    let inner = |filter| passes(s, t, filter, from, slot, words);
    if let Filter::OneOf(Objects::AttachedTo) = filter {
        return s.object(from).attached_to() == Some(slot);
    }
    if let Filter::OneOf(Objects::This) = filter {
        from == slot
    } else if let Some(host) = attached_to_a(filter) {
        // "Attached to permanents you control": "you" is still the controller of `from`.
        (s.object(slot).attached_to()).is_some_and(|on| passes(s, t, host, from, on, words))
    } else if let Filter::Not(filter) = filter {
        !inner(*filter)
    } else if let Filter::All(filters) = filter {
        filters.iter().all(|&filter| inner(filter))
    } else if let Filter::AnyOf(filters) = filter {
        filters.iter().any(|&filter| inner(filter))
    } else if let Filter::AttachedTo(objects) = filter {
        // "Each Aura and Equipment attached to it": to `from`, or else to what `from` is on.
        let host = if matches!(objects, Objects::This) {
            Some(from)
        } else {
            s.object(from).attached_to()
        };
        host.is_some() && s.object(slot).attached_to() == host
    } else if let Filter::InCombatWith(side, Objects::This) = filter {
        s.is_in_block_with(slot, side, from)
    } else if let Filter::InCombatWith(side, Objects::AttachedTo) = filter {
        (s.object(from).attached_to()).is_some_and(|host| s.is_in_block_with(slot, side, host))
    } else if let Filter::Chosen(kind) = filter {
        chose(s, t, kind, from, slot)
    } else {
        filter.matches(s, t, slot, s.controller(from), words)
    }
}

/// Whether the permanent in `slot` has the value of `kind` that `from` chose (see CR 607.2d).
fn chose<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: ChosenKind,
    from: L::Slot,
    slot: L::Slot,
) -> bool {
    if kind == ChosenKind::CardName {
        return s.has_chosen_name(t, from, slot);
    }
    s.chosen_of(from, kind).is_some_and(|value| {
        if kind == ChosenKind::Parity {
            return value.is_parity_of(s.mana_value(t, slot));
        }
        let (types, colors) = (s.types(t, slot), s.colors(t, slot));
        value.is_of(t, types, colors, s.subtypes_now(t, slot))
    })
}
