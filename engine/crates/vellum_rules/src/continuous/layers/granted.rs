//! Static abilities granted to permanents in layer 6 whose effects the layers apply: one
//! whose effect belongs to an earlier layer is found only once that layer has applied, so the
//! layers run once more with it present.
//!
//! Implements: none. Lists the effects of static abilities granted in the layers.

use vellum_kernel::derive::Rederive;
use vellum_kernel::event::{ReplacementKind, Replaces};
use vellum_kernel::static_ability::Inputs;

use crate::card::{Ability, GrantIx};
use crate::fixed::Full;
use crate::layout::{Layout, Queue, index};
use crate::state::{AbilityMask, GrantRef, GrantRow, GrantSource};
use crate::table::{Capabilities, Capability, GameTable};

use super::{Applying, Listed, list_static};

/// The most times one recompute runs the layers: once, and again for each time a static
/// ability granted in layer 6 is found that the run before did not apply ([`Granted`]).
pub(super) const PASSES: u8 = 3;

/// The static abilities with a continuous effect that a run of the layers found granted to
/// permanents in layer 6, by the battlefield position of the permanent and what grants it.
/// An effect of such an ability may belong to a layer before 6, which had applied by the
/// time the ability was found, so the layers run once more with it present ([CR 613.1]):
/// "all applicable continuous effects are applied in a series of layers in the following
/// order". A game none of whose cards grants such an ability ([`Capability::GrantsLayerEffect`])
/// runs them once.
///
/// [CR 613.1]: https://yawgatog.com/resources/magic-rules/#R6131
pub(super) type Granted<L> = Option<<L as Layout>::Queue<GrantedTo<L>, 8>>;

/// One static ability of a [`Granted`]: the battlefield position of the permanent it is
/// granted to, and what grants it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct GrantedTo<L: Layout> {
    pub(super) at: u16,
    pub(super) row: GrantRow<L>,
}

/// Filler for the list's unused places.
impl<L: Layout> Default for GrantedTo<L> {
    fn default() -> Self {
        GrantedTo {
            at: 0,
            row: GrantRow::default(),
        }
    }
}

/// The entries of a [`Granted`], none if it has none.
pub(super) fn slice<L: Layout>(
    granted: Option<&<L as Layout>::Queue<GrantedTo<L>, 8>>,
) -> &[GrantedTo<L>] {
    granted.map_or(&[], |g| g.as_slice())
}

/// The static abilities with a continuous effect granted to the permanents now ([`Granted`]),
/// in battlefield order. [`Full`] if they are more than it has places for.
///
/// Out of line: only a game with a card that grants one comes here.
#[inline(never)]
pub(super) fn granted_layer_effects<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
) -> Result<Granted<L>, Full> {
    let mut found: Granted<L> = None;
    let rows = s.grant_rows();
    for (i, permanent) in s.rows().iter().enumerate() {
        let granted = permanent.granted;
        for row in
            (rows.iter().enumerate()).filter_map(|(k, row)| granted.has_row(k).then_some(row))
        {
            let Some(grant) = row.as_grant_ref() else {
                continue;
            };
            if grant.ability(t).layer().is_some() {
                // The layout index names every battlefield position.
                let at = index::<L>(i).into();
                found
                    .get_or_insert_with(Default::default)
                    .push(GrantedTo { at, row: *row })?;
            }
        }
    }
    Ok(found)
}

/// What a game can do with a card that grants a replacement effect the rules read of the permanent
/// that has it ([`replacing`]).
pub(super) const GRANTS_REPLACEMENTS: Capabilities = Capabilities::any_of([
    Capability::GrantsDamageReplacement,
    Capability::MayDieOntoLibrary,
    Capability::GrantsLeavingExiled,
    Capability::GrantsOtherReplacement,
]);

/// The kinds of event that the replacement effects granted to permanents now replace: of a permanent's
/// own damage, death or leaving ([`vellum_kernel::listener::replaces_for_itself`]), or for the player
/// who controls it ([`vellum_kernel::listener::replaces_another_event`]).
///
/// Out of line: only a game with a card that grants one comes here.
#[cold]
#[inline(never)]
pub(super) fn replacing<L: Layout>(s: &Rederive<'_, L>, t: &GameTable) -> Replaces {
    let mut replacing = Replaces::NONE;
    if t.can(Capability::GrantsDamageReplacement)
        && replaces(s, t, &vellum_kernel::listener::replaces_own_damage)
    {
        replacing |= Replaces::kind(ReplacementKind::Damage);
    }
    if t.can(Capability::MayDieOntoLibrary)
        && replaces(s, t, &vellum_kernel::listener::replaces_own_death)
    {
        replacing |= Replaces::kind(ReplacementKind::Move) | ReplacementKind::MoveChoice;
    }
    if t.can(Capability::GrantsLeavingExiled)
        && replaces(s, t, &vellum_kernel::listener::replaces_own_leaving)
    {
        replacing |= Replaces::kind(ReplacementKind::Move);
    }
    if t.can(Capability::GrantsOtherReplacement) {
        replacing |= replacing_others(s, t);
    }
    replacing
}

/// The kinds of event that the replacement effects granted to permanents now replace for the players
/// who control them ([`vellum_kernel::listener::replaces_another_event`]).
///
/// Out of line: only a game with a card that grants one comes here.
#[cold]
#[inline(never)]
pub(super) fn replacing_others<L: Layout>(s: &Rederive<'_, L>, t: &GameTable) -> Replaces {
    let mut found = Replaces::NONE;
    for kind in [ReplacementKind::Draw, ReplacementKind::Counters] {
        let is = |ability: &vellum_card::Ability| {
            vellum_kernel::listener::replaces_another_event(ability) == Some(kind)
        };
        if replaces(s, t, &is) {
            found = found | kind;
        }
    }
    found
}

/// Whether a permanent now has a granted ability that `is` accepts, a replacement effect about that
/// permanent ([`vellum_kernel::listener::replaces_for_itself`]), which no face says. It is not among the
/// abilities of a permanent that lost its abilities after it was granted (see CR 613.7).
///
/// Out of line: only a game with a card that grants one comes here.
#[cold]
#[inline(never)]
pub(super) fn replaces<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    is: &dyn Fn(&vellum_card::Ability) -> bool,
) -> bool {
    s.grant_rows().iter().enumerate().any(|(k, row)| {
        (row.ability(t)).is_some_and(is)
            && s.rows()
                .iter()
                .any(|permanent| permanent.granted.has_row(k))
    })
}

/// `inputs`, what the static abilities so far read that no layer writes, with what those of
/// `granted` read added ([`Inputs::of_granted`]).
#[cold]
pub(super) fn inputs<L: Layout>(t: &GameTable, granted: &[GrantedTo<L>], inputs: Inputs) -> Inputs {
    (granted.iter()).fold(inputs, |inputs, to| {
        inputs.union(Inputs::of_granted(to.row.grant_ref().ability(t)))
    })
}

/// Lists the layer effects of the static abilities granted in the previous pass.
#[cold]
pub(super) fn list_static_effects<L: Layout>(
    s: &Rederive<'_, L>,
    list: &mut Option<Applying<L>>,
    t: &GameTable,
    granted: &<L as Layout>::Queue<GrantedTo<L>, 8>,
) -> Result<(), Full> {
    let mut listed = Ok(());
    for &GrantedTo { at, row } in granted.as_slice() {
        let grant = row.grant_ref();
        let ability = grant.ability(t);
        let Some(spec) = ability.layer() else {
            unreachable!("only granted abilities with a continuous effect are kept");
        };
        let on = Listed {
            at: usize::from(at),
            order: GRANTED | grant.grant.get(),
            source: grant.card,
            face: grant.printed(t).0,
            grant_source: Some(row.source),
        };
        listed = listed.and(list_static(s, t, list, on, ability, spec));
    }
    listed
}

/// The timestamp of a static ability of a permanent whose own timestamp is `own`, granted by
/// `source` or printed on its face (see [CR 613.7a]): "A continuous effect generated by a static
/// ability has the same timestamp as the object the static ability is on, or the timestamp of the
/// effect that created the ability, whichever is later." So "Other creatures you control have
/// indestructible", which an effect grants in layer 6, applies in that layer after the effect that
/// grants it. A counter's grant names no one effect, and no counter grants a static ability.
///
/// [CR 613.7a]: https://yawgatog.com/resources/magic-rules/#R6137a
#[inline]
pub(super) fn timestamp_with<L: Layout>(
    s: &Rederive<'_, L>,
    own: u16,
    source: Option<GrantSource<L>>,
) -> u16 {
    match source {
        None | Some(GrantSource::Counter) => own,
        Some(GrantSource::Permanent(granter)) => own.max(s.object(granter).timestamp()),
        Some(GrantSource::Sticker(index)) => {
            (s.sticker_timestamp(index)).map_or(own, |created| own.max(created))
        }
        Some(GrantSource::Effect(index)) => {
            let created = s.layer_effects().nth(index.into());
            created.map_or(own, |(effect, ..)| own.max(effect.timestamp))
        }
    }
}

/// The [`Apply::order`] of a static ability granted to a permanent: this bit, with the
/// ability's index among its granting card's grants. It comes after the abilities of the
/// permanent's face where they share its timestamp ([`timestamp_with`]).
pub(super) const GRANTED: u8 = 0x80;

/// Whether the permanent at battlefield position `at` has a row of the table of grants, of
/// those written so far in this run of the layers, that grants it the static ability `a` is a
/// part of ([`GRANTED`]).
pub(super) fn granted_so_far<L: Layout>(
    s: &Rederive<'_, L>,
    at: usize,
    a: &super::Apply<L>,
) -> bool {
    let grant = GrantIx::new(a.order & !GRANTED);
    let granted = s.rows()[at].granted;
    (s.grant_rows().iter().enumerate()).any(|(k, row)| {
        granted.has_row(k)
            && !row.is_lent()
            && (row.card, row.grant, Some(row.source)) == (a.source, grant, a.grant_source)
    })
}

/// The unresolved layer change for a static ability part whose value is read as the layers
/// apply (`LayerChange::Read` for an amount, `LayerChange::Lend` for `Modification::Lend`).
pub(super) fn unresolved_static_change<L: Layout>(
    modification: crate::card::Modification,
    face: crate::card::FaceIx,
    ability: crate::card::AbilityIx,
    part: u8,
) -> crate::state::LayerChange<L> {
    if matches!(modification, crate::card::Modification::Lend(_)) {
        crate::state::LayerChange::Lend {
            face,
            ability,
            part,
        }
    } else {
        crate::state::LayerChange::Read {
            layer: vellum_kernel::effects::read_layer(modification),
            face,
            ability,
            part,
        }
    }
}

/// The static ability of `source` that a [`crate::state::LayerChange::Read`] names: the one at
/// `ability` of `face`, or, with the bit [`GRANTED`], the one at the place below it among the
/// grants of all the card's faces, which a permanent was granted or a copy exception gave it.
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads a static ability by the card, face and place its layer change recorded"
)]
pub(super) fn read_by<L: Layout>(
    t: &GameTable,
    source: L::Card,
    face: crate::card::FaceIx,
    ability: crate::card::AbilityIx,
) -> &'static Ability {
    if ability.get() & GRANTED == 0 {
        return &t.def(source).face(face).abilities[ability.index()];
    }
    GrantRef::<L> {
        card: source,
        grant: GrantIx::new(ability.get() & !GRANTED),
    }
    .ability(t)
}

/// The zero-based place of `(face, ability, part)` among `source`'s [`crate::card::Modification::Lend`]
/// parts across all its faces, stored in a lent row of the table of grants.
#[allow(
    clippy::disallowed_methods,
    reason = "indexes a lending static ability on its printed card definition"
)]
fn lent_index<L: Layout>(
    t: &GameTable,
    source: L::Card,
    face: crate::card::FaceIx,
    ability: crate::card::AbilityIx,
    part: u8,
) -> u8 {
    let mut seen: u8 = 0;
    for (f_ix, f) in t.def(source).faces.iter().enumerate() {
        for (a_ix, a) in f.abilities.iter().enumerate() {
            let Some(spec) = a.layer() else { continue };
            for (p_ix, m) in spec.modifications.iter().enumerate() {
                if matches!(m, crate::card::Modification::Lend(_)) {
                    if f_ix == usize::from(face.get())
                        && a_ix == ability.index()
                        && p_ix == usize::from(part)
                    {
                        return seen;
                    }
                    seen += 1;
                }
            }
        }
    }
    unreachable!("a LayerChange::Lend names a Modification::Lend on its card")
}

/// The row of the table of grants for `change`, a part of an effect from `granter` printed on
/// `source`, if it lends abilities.
#[inline]
pub(super) fn lent_row<L: Layout>(
    t: &GameTable,
    source: L::Card,
    change: crate::state::LayerChange<L>,
    granter: Option<GrantSource<L>>,
) -> Option<GrantRow<L>> {
    if let crate::state::LayerChange::LendCard { card, .. } = change {
        let effect = granter.expect("a resolved effect that lends a card");
        return Some(GrantRow::lent_by_effect(card, effect));
    }
    let crate::state::LayerChange::Lend {
        face,
        ability,
        part,
    } = change
    else {
        return None;
    };
    let Some(GrantSource::Permanent(lender)) = granter else {
        unreachable!("a lending effect is a static ability of a permanent");
    };
    let place = lent_index::<L>(t, source, face, ability, part);
    Some(GrantRow::lent(source, lender, place))
}

/// The row that `a` adds to the table of grants as it applies, if it lends abilities.
pub(super) fn lending_row<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    a: &super::Apply<L>,
) -> Option<GrantRow<L>> {
    lent_row(t, a.source, a.change, granter(s, a))
}

/// Where the effect that supplies a grant comes from.
pub(super) fn granter<L: Layout>(
    s: &Rederive<'_, L>,
    a: &super::Apply<L>,
) -> Option<GrantSource<L>> {
    let from = (a.from)
        .map(|(from, _)| GrantSource::Permanent(s.battlefield()[super::position::<L>(from)]));
    // "Your" in a protection is the controller of the permanent with the ability, and its chosen
    // value that permanent's, whatever granted it the ability.
    if let crate::state::LayerChange::Protect { .. } = a.change {
        from.or(a.grant_source)
    } else {
        a.grant_source.or(from)
    }
}

/// The static ability `a`, a part of whose effect it is: an ability of its permanent's face,
/// one granted to the permanent ([`GRANTED`]), or one of a card under it ([`super::merged::MERGED`]).
#[allow(
    clippy::disallowed_methods,
    reason = "the static ability index names the face up on the battlefield"
)]
pub(super) fn static_ability_of<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    from: L::Index,
    a: &super::Apply<L>,
) -> &'static Ability {
    if a.order & GRANTED != 0 {
        GrantRef::<L> {
            card: a.source,
            grant: GrantIx::new(a.order & !GRANTED),
        }
        .ability(t)
    } else if a.order & super::merged::MERGED != 0 {
        super::merged::ability(s, t, s.battlefield()[super::position::<L>(from)], a)
    } else {
        &s.definition(s.battlefield()[super::position::<L>(from)])
            .face(t)
            .abilities[usize::from(a.order)]
    }
}
