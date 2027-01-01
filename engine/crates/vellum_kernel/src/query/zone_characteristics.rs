//! Characteristics off the battlefield: the continuous effects that reach objects in every
//! zone, and the reads that apply them.
//!
//! Implements: none. Applies the layer changes selected for zones outside the battlefield.
//!
//! Layer results exist only for permanents ([`crate::state::Derived`], one row for each
//! battlefield position). Anywhere else an object's characteristics are computed when they
//! are read: its copiable values, then the continuous effects that reach other zones, in the
//! order they apply (see [CR 613.1]): "The values of an object's characteristics are determined
//! by starting with the actual object. ... Then all applicable continuous effects are
//! applied in a series of layers in the following order". Such effects are rare, so the
//! recompute of the layers lists them, at most [`ELSEWHERE`], beside the layer results, and a
//! game with none pays one test of the list's length for each read.
//!
//! The object's own static ability can also work in its current zone (see [CR 604.2]):
//! "These effects are active ... as long as the object with the ability remains in the
//! appropriate zone". Its type changes apply in layer 4, and its colors in layer 5.
//!
//! A resolved effect can change the card types and subtypes of one spell, as "it is a Vampire in
//! addition to its other types" does of a spell cast by the permission that says it. It applies in
//! layer 4 too, and goes on with the permanent the spell becomes (see CR 400.7a).
//!
//! An effect reaching other objects is a static ability of a permanent or an emblem whose affected set is
//! [`vellum_card::Objects::Everywhere`]. The card table admits only those whose parts change
//! card types, subtypes and colors (layers 4 and 5, `vellum_card`'s `Malformed::Everywhere`),
//! which this module applies, or grant escape, retrace or mayhem to cards in a graveyard, which the
//! casting rules ask of a card there ([`State::escape_from`], [`State::retrace_from`],
//! [`State::mayhem_from`]), or give such cards an activated ability ([`State::card_grants`]).
//!
//! [CR 604.2]: https://yawgatog.com/resources/magic-rules/#R6042
//! [CR 613.1]: https://yawgatog.com/resources/magic-rules/#R6131

mod colors;
mod pt;
mod spells;

use vellum_card::{
    CastingOption, Colors, Condition, FaceIx, Filter, FlashbackCost, Layer, LayerSpec,
    Modification, Objects, Players, Subtype, Supertypes, TurnPhase, TurnPoint, Types, Words, Zone,
};

use crate::chosen::ChosenValue;
use crate::copiable::Copiable;

use crate::effects::LayerChange;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::object::GrantRef;
use crate::reference::{CardIn, Graveyard};
use crate::state::State;
use crate::subtypes::GameSubtypes;
use crate::table::{Capability, GameTable};

/// How many effects that reach other zones the list holds in a fixed layout. A fifth is
/// [`crate::fixed::Full`], and the game stalls into a layout whose list grows.
pub const ELSEWHERE: usize = 4;

/// One part of a continuous effect that reaches objects off the battlefield: the part at
/// `part` of the static ability at `ability` of the face of the permanent or emblem in `source`. The
/// change it makes is read from the face when it applies ([`State::reach_change`]), so each
/// entry is three bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Reach<L: Layout> {
    /// The permanent or emblem with the static ability, whose controller reads its filter
    /// (see [CR 109.5]): "For a static ability, this is the current controller of the object
    /// it's on."
    ///
    /// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
    pub source: L::Slot,
    /// The ability's index on the face of that object.
    pub ability: u8,
    /// The part's index among the ability's modifications.
    pub part: u8,
}

impl<L: Layout> crate::relayout::Relayout for Reach<L> {
    type In<M: Layout> = Reach<M>;

    fn relayout<M: Layout>(&self) -> Reach<M> {
        Reach {
            source: crate::relayout::slot(self.source),
            ability: self.ability,
            part: self.part,
        }
    }
}

/// The list of effects that reach other zones, in the order they apply.
pub(crate) type Reaching<L> = <L as Layout>::Queue<Reach<L>, ELSEWHERE>;

/// The characteristics of an object off the battlefield that continuous effects there may
/// change, as far as the effects applied so far have changed them.
#[derive(Clone, Copy, Debug)]
pub struct SoFar {
    pub types: Types,
    pub supertypes: Supertypes,
    pub subtypes: GameSubtypes,
    pub colors: Colors,
    pub keywords: vellum_card::Keywords,
}

impl<L: Layout> State<L> {
    /// Whether the battlefield's layers applied a continuous effect reaching other zones.
    /// Queries use the copiable values and the object's own static abilities when this is
    /// false.
    #[inline]
    pub fn reaches_elsewhere(&self) -> bool {
        !self.elsewhere.is_empty()
    }

    /// Whether the object in `slot` is a card exiled face down, which has no characteristics
    /// (see CR 406.3a): only a game whose cards exile one face down reads it, through
    /// [`Capability::OtherZoneCharacteristics`].
    fn exiled_face_down(&self, slot: L::Slot) -> bool {
        let o = self.object(slot);
        o.face.is_face_down() && o.zone == Zone::Exile
    }

    /// The effects that reach objects off the battlefield, in the order they apply.
    #[inline]
    pub fn reaching(&self) -> &[Reach<L>] {
        self.elsewhere.as_slice()
    }

    /// The characteristics of the object in `slot`, which is not a permanent, after the
    /// effects that reach other zones: its copiable values, then each effect whose filter
    /// accepts it as the effects before left it, in the order they apply (see [CR 613.7]): "An
    /// effect with an earlier timestamp is applied before an effect with a later timestamp."
    ///
    /// Out of line: a game comes here while an effect reaches outside the battlefield,
    /// or for split cards and cards with their own off-battlefield static abilities.
    ///
    /// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
    #[cold]
    #[inline(never)]
    pub(crate) fn elsewhere(&self, t: &GameTable, slot: L::Slot) -> SoFar {
        self.trace_elsewhere(t, slot, |_, _, _| {})
    }

    /// Reads the same characteristics as a query outside the battlefield. Inspection
    /// records the values after each applicable effect (see CR 613.1). A missing
    /// source means the card's own characteristics or static abilities.
    pub fn trace_elsewhere(
        &self,
        t: &GameTable,
        slot: L::Slot,
        mut record: impl FnMut(Option<Reach<L>>, Option<Layer>, SoFar),
    ) -> SoFar {
        if self.exiled_face_down(slot) {
            let empty = SoFar {
                types: Types::NONE,
                supertypes: Supertypes::NONE,
                subtypes: GameSubtypes::NONE,
                colors: Colors::NONE,
                keywords: vellum_card::Keywords::NONE,
            };
            record(None, None, empty);
            return empty;
        }
        self.layer_elsewhere(
            t,
            (slot, self.object(slot).zone()),
            self.copiable(slot),
            self.words_of(slot),
            record,
        )
    }

    /// The subtypes of the object in `slot`: a permanent's after the layers, and elsewhere those
    /// it has where it is ([`State::has_subtype`] of each).
    pub fn subtypes_now(&self, t: &GameTable, slot: L::Slot) -> GameSubtypes {
        if self.object(slot).on_battlefield() {
            self.derived(slot).subtypes
        } else {
            self.elsewhere(t, slot).subtypes
        }
    }

    /// The characteristics a spell would have if cast with `face`. The card's chosen face
    /// supplies its starting values (see [CR 601.2a]): "It has all the characteristics of
    /// the card (or the copy of a card) associated with it". Effects that reach the stack
    /// then modify those values (see CR 613.1).
    ///
    /// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
    #[cold]
    #[inline(never)]
    pub fn spell_characteristics(&self, t: &GameTable, slot: L::Slot, face: FaceIx) -> SoFar {
        self.layer_elsewhere(
            t,
            (slot, Zone::Stack),
            self.copiable(slot).turned(t, face),
            Words::NONE,
            |_, _, _| {},
        )
    }

    fn layer_elsewhere(
        &self,
        t: &GameTable,
        at: (L::Slot, Zone),
        what: Copiable<L>,
        object_words: Words,
        mut record: impl FnMut(Option<Reach<L>>, Option<Layer>, SoFar),
    ) -> SoFar {
        let mut so_far = SoFar {
            types: what.types(t),
            supertypes: what.supertypes(t),
            subtypes: what.subtypes(t),
            colors: what.base_colors(t),
            keywords: what.keywords(t),
        };
        record(None, None, so_far);
        let self_static = what.facts(t).has_off_battlefield_static();
        if self_static {
            Self::apply_self_static_types(t, what, &object_words, &mut so_far);
            record(None, Some(Layer::Type), so_far);
        }
        if at.1 == Zone::Stack && self.spell_type_changes(at.0).next().is_some() {
            for change in self.spell_type_changes(at.0) {
                apply(t, &mut so_far, change);
            }
            record(None, Some(Layer::Type), so_far);
        }
        // Only a spell with a live effect can have color or keyword changes of its own.
        // Keep the timestamp scan out of queries for cards in other zones.
        let mut spell_colors =
            (at.1 == Zone::Stack && self.keyed.contains(at.0) && self.has_layer_effects())
                .then(|| self.spell_color_changes(at.0).peekable());
        let mut colors_pending = self_static || t.can(Capability::DefinesColor);
        for &reach in self.elsewhere.iter() {
            let Some((filter, change)) = self.reach_change(t, reach) else {
                continue;
            };
            if colors_pending && change.layer() >= Layer::Color {
                so_far.colors = self.colors_of(t, at.0, what, || object_words);
                record(None, Some(Layer::Color), so_far);
                colors_pending = false;
            }
            // See CR 613.7: "An effect with an earlier timestamp is applied before
            // an effect with a later timestamp." A later static effect can add a
            // color even after a spell has replaced all the earlier colors.
            if change.layer() >= Layer::Color
                && let Some(colors) = &mut spell_colors
            {
                while let Some((_, color)) = colors.next_if(|&(stamp, _)| {
                    change.layer() > Layer::Color || stamp < self.object(reach.source).timestamp()
                }) {
                    apply(t, &mut so_far, color);
                    record(None, Some(Layer::Color), so_far);
                }
            }
            // Escape, retrace, mayhem, dredge and flashback are abilities, read by `escape_from`,
            // `retrace_from`, `mayhem_from`, `dredge_from` and `flashback_from`, and so is one given
            // to cards, read by `card_grants`: no characteristic here.
            if matches!(
                change,
                LayerChange::GrantEscape
                    | LayerChange::GrantRetrace
                    | LayerChange::GrantJumpStart
                    | LayerChange::GrantBeamMeUp
                    | LayerChange::GrantMiracle
                    | LayerChange::GrantDredge
                    | LayerChange::GrantMayhem
                    | LayerChange::GrantFlashback
                    | LayerChange::GrantToCards
                    | LayerChange::GrantEncoreForManaValue
                    | LayerChange::ModifyPt(..)
            ) {
                continue;
            }
            let you = self.reach_controller(reach);
            // The filter is the source's text, read through the source's words.
            let words = self.words_of(reach.source);
            if crate::filter::passes_so_far(&filter, self, t, at, you, &words, &so_far) {
                apply(t, &mut so_far, change);
                record(Some(reach), Some(change.layer()), so_far);
            }
        }
        if colors_pending {
            so_far.colors = self.colors_of(t, at.0, what, || object_words);
            record(None, Some(Layer::Color), so_far);
        }
        if let Some(colors) = spell_colors {
            for (_, color) in colors {
                apply(t, &mut so_far, color);
                record(None, Some(Layer::Color), so_far);
            }
            let keys = self.spell_keywords(at.0);
            if !keys.is_empty() {
                so_far.keywords = so_far.keywords.union(keys);
                record(None, Some(Layer::Ability), so_far);
            }
        }
        so_far
    }

    /// Type changes from the card's own text and, for a spell, from effects on it, without effects
    /// from the battlefield.
    #[cold]
    #[inline(never)]
    pub(crate) fn types_without_reach(&self, t: &GameTable, slot: L::Slot) -> Types {
        if self.exiled_face_down(slot) {
            return Types::NONE;
        }
        let what = self.copiable(slot);
        let mut types = what.types(t);
        if what.facts(t).has_off_battlefield_static() {
            for part in self_static_parts(what, t) {
                if let Modification::AddTypes(added) = part {
                    types = types.union(added);
                }
            }
        }
        if self.object(slot).zone() == Zone::Stack {
            for change in self.spell_type_changes(slot) {
                if let LayerChange::AddTypes(added) = change {
                    types = types.union(added);
                }
            }
        }
        types
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn has_subtype_without_reach(
        &self,
        t: &GameTable,
        slot: L::Slot,
        subtype: Subtype,
    ) -> bool {
        let what = self.copiable(slot);
        if what.facts(t).has_off_battlefield_static()
            || (self.object(slot).zone() == Zone::Stack
                && self.spell_type_changes(slot).next().is_some())
        {
            return self
                .elsewhere(t, slot)
                .subtypes
                .contains(t.subtypes(), subtype);
        }
        let o = self.object(slot);
        if t.def(o.card).shape.is_split() && o.zone() != Zone::Stack && !o.on_battlefield() {
            return what.subtypes(t).contains(t.subtypes(), subtype);
        }
        what.face(t)
            .subtypes
            .read(&self.words_of(slot))
            .contains(subtype)
    }

    /// A static ability may state the zones it works in (see [CR 113.6b]): "An ability
    /// that states which zones it functions in functions only from those zones." When
    /// the card is outside the battlefield, apply its own type changes in layer 4
    /// (see [CR 613.1d]): "Layer 4: Type-changing effects are applied."
    ///
    /// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
    /// [CR 613.1d]: https://yawgatog.com/resources/magic-rules/#R6131d
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "this pass applies only the three modifications that can add types and subtypes"
    )]
    fn apply_self_static_types(
        t: &GameTable,
        what: Copiable<L>,
        words: &Words,
        so_far: &mut SoFar,
    ) {
        for part in self_static_parts(what, t) {
            let change = match part {
                Modification::AddTypes(types) => LayerChange::AddTypes(types),
                Modification::AddSubtypeWord(word) => LayerChange::AddSubtype(word.read(words)),
                Modification::AddEveryCreatureType => LayerChange::AddEveryCreatureType,
                Modification::AddEveryNonbasicLandType => LayerChange::AddEveryNonbasicLandType,
                _ => continue,
            };
            apply(t, so_far, change);
        }
    }
}

/// The parts of the card's own static abilities that apply outside the battlefield.
pub(super) fn self_static_parts<L: Layout>(
    what: Copiable<L>,
    t: &GameTable,
) -> impl Iterator<Item = Modification> {
    what.face(t)
        .abilities
        .iter()
        .filter_map(|ability| {
            let spec = ability.layer().filter(|spec| {
                spec.is_off_battlefield_self_static() || ability.defines_own_subtypes()
            })?;
            crate::coverage::hit(ability);
            Some(spec)
        })
        .flat_map(|spec| spec.modifications.iter().copied())
}

impl<L: Layout> State<L> {
    /// The first effect that gives this graveyard card escape (see [CR 702.138a]):
    /// "Escape represents a static ability that functions while the card with escape is in
    /// a player's graveyard." The filter sees the card after any changes to its types
    /// or colors, since escape is granted in layer 6.
    ///
    /// [CR 702.138a]: https://yawgatog.com/resources/magic-rules/#R702138a
    #[cold]
    #[inline(never)]
    pub fn escape_from(&self, t: &GameTable, card: CardIn<Graveyard, L>) -> Option<Reach<L>> {
        self.granted_from(t, card.slot(), |m| m == Modification::GrantEscape)
    }

    /// Whether the object in `slot` has escape: its face lists an escape cost, or it is a card in
    /// a graveyard that an effect gives one ([`State::escape_from`]). The table marks such an
    /// object; the casting rules ask each way to cast it apart.
    pub fn has_escape(&self, t: &GameTable, slot: L::Slot) -> bool {
        let printed = t.can(Capability::GraveyardCasts)
            && (self.copiable(slot).face(t).casting.iter())
                .any(|option| matches!(option, CastingOption::Escape { .. }));
        printed
            || self.reaches_elsewhere()
                && (self.card_in(self.object_ref(slot), Graveyard))
                    .is_some_and(|card| self.escape_from(t, card).is_some())
            || self.resolved_escapes(t, slot) != 0
    }

    /// The first effect that gives this graveyard card retrace now (see [CR 702.81a]): "Retrace is a
    /// static ability that functions while the card with retrace is in a player's graveyard."
    /// The filter sees the card after any changes to its types or colors, since retrace is
    /// granted in layer 6 (see [CR 613.1f]): "Layer 6: Ability-adding effects, keyword counters,
    /// ability-removing effects, and effects that say an object can't have an ability are
    /// applied." The effect's condition, as Six's "During your turn", is read now.
    ///
    /// [CR 702.81a]: https://yawgatog.com/resources/magic-rules/#R70281a
    /// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
    #[cold]
    #[inline(never)]
    pub fn retrace_from(&self, t: &GameTable, card: CardIn<Graveyard, L>) -> Option<Reach<L>> {
        self.granted_from(t, card.slot(), |m| m == Modification::GrantRetrace)
    }

    /// The first effect that gives this graveyard card jump-start now (see [CR 702.133a]):
    /// "Jump-start appears on some instants and sorceries. It represents two static abilities:
    /// one that functions while the card is in a player's graveyard and another that functions
    /// while the card is on the stack." Read as [`State::retrace_from`] is.
    ///
    /// [CR 702.133a]: https://yawgatog.com/resources/magic-rules/#R702133a
    #[cold]
    #[inline(never)]
    pub fn jump_start_from(&self, t: &GameTable, card: CardIn<Graveyard, L>) -> Option<Reach<L>> {
        self.granted_from(t, card.slot(), |m| m == Modification::GrantJumpStart)
    }

    /// The first effect that gives this graveyard card mayhem now, for a mayhem cost equal to
    /// its mana cost (see CR 702.187b). Whether its player discarded it this turn is
    /// [`State::discarded_this_turn_by`]. The filter sees the card after any changes to its
    /// types or colors, since mayhem is granted in layer 6 (see CR 613.1f).
    #[cold]
    #[inline(never)]
    pub fn mayhem_from(&self, t: &GameTable, card: CardIn<Graveyard, L>) -> Option<Reach<L>> {
        self.granted_from(t, card.slot(), |m| m == Modification::GrantMayhem)
    }

    /// The first effect that gives this graveyard card dredge now, and its N (see
    /// [CR 702.52a]): "Dredge is a static ability that functions only while the card with dredge
    /// is in a player's graveyard." Read as [`State::retrace_from`] is.
    ///
    /// [CR 702.52a]: https://yawgatog.com/resources/magic-rules/#R70252a
    #[cold]
    #[inline(never)]
    pub fn dredge_from(&self, t: &GameTable, card: CardIn<Graveyard, L>) -> Option<(Reach<L>, u8)> {
        let grants = |m| matches!(m, Modification::GrantDredge(_));
        let reach = self.granted_from(t, card.slot(), grants)?;
        let part = self.reach_spec(t, reach).modifications[usize::from(reach.part)];
        let Modification::GrantDredge(n) = part else {
            unreachable!("the part that grants dredge");
        };
        Some((reach, n))
    }

    /// The last effect that gives this graveyard card flashback now for a cost that `accepts`, and
    /// that cost
    /// (see [CR 702.34a]): "It represents two static abilities: one that functions while the card
    /// is in a player’s graveyard and another that functions while the card is on the stack."
    /// Read as [`State::retrace_from`] is, with the effect's condition, as Iroh, Grand Lotus's
    /// "During your turn", read now.
    ///
    /// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
    #[cold]
    #[inline(never)]
    pub fn flashback_from(
        &self,
        t: &GameTable,
        card: CardIn<Graveyard, L>,
        accepts: &dyn Fn(FlashbackCost) -> bool,
    ) -> Option<(Reach<L>, FlashbackCost)> {
        let grants = |m| matches!(m, Modification::GrantFlashback { cost } if accepts(cost));
        let reach = self.granted_from(t, card.slot(), grants)?;
        let part = self.reach_spec(t, reach).modifications[usize::from(reach.part)];
        let Modification::GrantFlashback { cost } = part else {
            unreachable!("the part that grants flashback");
        };
        Some((reach, cost))
    }

    /// The first effect that grants the card in `slot` the ability `granted` accepts (escape,
    /// retrace, mayhem or flashback) now. The part's modification is tested as printed, before anything is
    /// resolved, so a game with effects of other kinds reads little. The effect's condition,
    /// the only kind the card table admits on such an effect, asks whose turn it is, of the
    /// controller of the effect's source (see [CR 109.5]): "For a static ability, this is the
    /// current controller of the object it's on."
    ///
    /// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
    fn granted_from(
        &self,
        t: &GameTable,
        slot: L::Slot,
        granted: impl Fn(Modification) -> bool,
    ) -> Option<Reach<L>> {
        let mut so_far = None;
        let removes = |m| matches!(m, Modification::LoseAllAbilities);
        let mut found = None;
        // Apply layer 6 ability grants and removals in timestamp order (see CR 613.1f).
        for &reach in self.elsewhere.iter() {
            if self.reach_grants(t, slot, reach, &granted, &mut so_far) {
                found = Some(reach);
            } else if self.reach_grants(t, slot, reach, &removes, &mut so_far) {
                found = None;
            }
        }
        found
    }

    /// Whether the effect `reach` names grants the card in `slot` the ability `granted` accepts now
    /// ([`State::granted_from`]). `so_far` keeps the card's characteristics between the effects.
    pub(super) fn reach_grants(
        &self,
        t: &GameTable,
        slot: L::Slot,
        reach: Reach<L>,
        granted: &impl Fn(Modification) -> bool,
        so_far: &mut Option<SoFar>,
    ) -> bool {
        self.reach_grants_in(t, (slot, self.object(slot).zone()), reach, granted, so_far)
    }

    /// [`State::reach_grants`] of a card as though it were in this zone: a spell being cast has what
    /// an effect gave its card in the zone it was cast from.
    pub(super) fn reach_grants_in(
        &self,
        t: &GameTable,
        at: (L::Slot, Zone),
        reach: Reach<L>,
        granted: &impl Fn(Modification) -> bool,
        so_far: &mut Option<SoFar>,
    ) -> bool {
        let spec = self.reach_spec(t, reach);
        if !granted(spec.modifications[usize::from(reach.part)]) {
            return false;
        }
        // A dependency check asks this while the layers are being applied (see CR 613.8a: "An
        // effect is said to “depend on” another if (a) it's applied in the same layer (and, if
        // applicable, sublayer) as the other effect"), when only the results so far hold a
        // permanent's controller.
        // https://yawgatog.com/resources/magic-rules/#R6138a
        let you = match self.battlefield_position(reach.source) {
            Some(i) => self.derived[i].controller,
            None => self.controller(reach.source),
        };
        if let Some(condition) = &spec.condition
            && !self.turn_condition_holds(condition, you)
        {
            return false;
        }
        let Objects::Everywhere(filter) = spec.affected else {
            unreachable!("the layers list only abilities that reach every zone");
        };
        let so_far = *so_far.get_or_insert_with(|| self.elsewhere(t, at.0));
        let words = self.words_of(reach.source);
        crate::filter::passes_so_far(&filter, self, t, at, you, &words, &so_far)
    }

    /// The abilities that static abilities give the card in `slot` in its graveyard or hand, or as a
    /// spell, now ([`Modification::GrantToCards`]), in the order those effects apply: each printed among the
    /// grants of the face whose static ability gives it. The filter sees the card after any changes
    /// to its types or colors, since layer 6 gives abilities (see CR 613.1f).
    pub(crate) fn static_card_grants<'s>(
        &'s self,
        t: &'s GameTable,
        slot: L::Slot,
    ) -> impl Iterator<Item = GrantRef<L>> + 's {
        let granted = |m| {
            matches!(
                m,
                Modification::GrantToCards(_) | Modification::GrantEncoreForManaValue
            )
        };
        let given = matches!(
            self.object(slot).zone(),
            Zone::Graveyard | Zone::Hand | Zone::Stack
        );
        let after = if given && self.reaches_elsewhere() {
            self.last_graveyard_ability_loss(t, slot)
                .map(|(idx, _)| idx)
        } else {
            None
        };
        let mut so_far = None;
        (self.elsewhere.iter().copied().enumerate())
            .filter(move |&(idx, reach)| {
                given
                    && after.is_none_or(|cut| idx > cut)
                    && self.reach_grants(t, slot, reach, &granted, &mut so_far)
            })
            .map(move |(_, reach)| {
                let part = self.reach_spec(t, reach).modifications[usize::from(reach.part)];
                let (card, face) = self.definition(reach.source).record(t);
                if let Modification::GrantToCards(grant) = part {
                    GrantRef::on_face(t, card, face, grant)
                } else {
                    debug_assert!(matches!(part, Modification::GrantEncoreForManaValue));
                    GrantRef::encore_for_mana_value(card)
                }
            })
    }

    /// Whether `condition`, which asks only whose turn it is, or which phase of whose turn, holds
    /// for `you` (see [CR 102.1]): "The active player is the player whose turn it is."
    ///
    /// [CR 102.1]: https://yawgatog.com/resources/magic-rules/#R1021
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "the card table admits only turn conditions on these effects"
    )]
    fn turn_condition_holds(&self, condition: &Condition, you: Seat) -> bool {
        match condition {
            Condition::TurnOf(Players::You) => self.turn().active() == you,
            Condition::TurnOf(Players::EachOpponent) => {
                self.are_opponents(self.turn().active(), you)
            }
            Condition::During {
                turn: Some(players),
                point: TurnPoint::Phase(phase),
            } => {
                TurnPhase::of(self.turn().step()) == *phase
                    && self.turn_condition_holds(&Condition::TurnOf(*players), you)
            }
            Condition::Not(inner) => !self.turn_condition_holds(inner, you),
            _ => unreachable!("the card table admits only a turn condition here"),
        }
    }

    /// The continuous effect of the static ability `reach` names, as its source's face prints it.
    pub(super) fn reach_spec(&self, t: &GameTable, reach: Reach<L>) -> &'static LayerSpec {
        let ability = &self.definition(reach.source).face(t).abilities[usize::from(reach.ability)];
        let Some(spec) = ability.layer() else {
            unreachable!("the layers list only static abilities with a continuous effect");
        };
        spec
    }

    /// The controller of the effect `reach` names, that of its source. The layers read it too,
    /// for the colors of a card in exile that a power counts in layer 7a: their results are not
    /// complete then, but layer 2 has settled every controller. So this reads the rows as they
    /// are, without [`State::derived`]'s test that they are complete.
    fn reach_controller(&self, reach: Reach<L>) -> Seat {
        (self.battlefield_position(reach.source)).map_or_else(
            || self.object(reach.source).base_controller,
            |at| self.derived[at].controller,
        )
    }

    /// The filter of the effect `reach` names and the change its part makes: the part as the
    /// layers resolve it for the source's controller, the chosen value read from the source.
    /// `None` if the part refers to a chosen value the source does not have.
    fn reach_change(&self, t: &GameTable, reach: Reach<L>) -> Option<(Filter, LayerChange)> {
        let spec = self.reach_spec(t, reach);
        let Objects::Everywhere(filter) = spec.affected else {
            unreachable!("the layers list only abilities that reach every zone");
        };
        let modification = spec.modifications[usize::from(reach.part)];
        let you = self.reach_controller(reach);
        let words = self.words_of(reach.source);
        let resolved = LayerChange::resolve(modification, t, you, &words, &|kind| {
            self.chosen_of(reach.source, kind)
                .map(ChosenValue::relayout)
        })
        .expect("these changes have no layout-dependent quantities");
        match resolved {
            crate::effects::Resolved::Apply(change) => Some((filter, change)),
            crate::effects::Resolved::Skip => None,
            crate::effects::Resolved::ReadInLayers => {
                unreachable!(
                    "the card table admits only changes of types and colors, and escape, here"
                )
            }
        }
    }

    /// The color chosen as the permanent in `slot` entered (see [CR 105.4]): "If a player is
    /// asked to choose a color, they must choose one of the five colors." None if no color
    /// was chosen for it, as for a permanent that entered without the replacement that asks.
    ///
    /// [CR 105.4]: https://yawgatog.com/resources/magic-rules/#R1054
    #[inline]
    pub fn chosen_color(&self, slot: L::Slot) -> Colors {
        match self.chosen_of(slot, vellum_card::ChosenKind::Color) {
            Some(ChosenValue::Color(colors)) => colors,
            _ => Colors::NONE,
        }
    }
}

/// Applies `change`, a change of layer 4, 5 or 6, to characteristics off the battlefield, as the
/// layers apply it to a permanent.
fn apply(t: &GameTable, so_far: &mut SoFar, change: LayerChange) {
    match change {
        // see CR 613.1d: "Layer 4: Type-changing effects are applied. These include effects that
        // change an object's card type, subtype, and/or supertype."
        LayerChange::AddTypes(types) => so_far.types = so_far.types.union(types),
        LayerChange::AddSupertypes(set) => so_far.supertypes = so_far.supertypes.union(set),
        LayerChange::RemoveSupertypes(set) => {
            so_far.supertypes = so_far.supertypes.minus(set);
        }
        // see CR 205.1a: "If an object's card type is removed, the subtypes correlated with that
        // card type will remain if they are also the subtypes of a card type the object
        // currently has; otherwise, they are also removed".
        LayerChange::RemoveTypes(types) => {
            so_far.types = so_far.types.minus(types);
            so_far.subtypes = so_far.subtypes.of_types(t.subtypes(), so_far.types);
        }
        LayerChange::SetTypes(types) => {
            so_far.types = types;
            so_far.subtypes = so_far.subtypes.of_types(t.subtypes(), types);
        }
        LayerChange::RemoveSubtype(subtype) => {
            so_far.subtypes = so_far.subtypes.without(t.subtypes(), subtype);
        }
        LayerChange::AddSubtype(subtype) => {
            so_far.subtypes = so_far.subtypes.with(t.subtypes(), subtype);
        }
        // see CR 205.1a: "when an effect sets one or more of an object's subtypes, the new
        // subtype(s) replaces any existing subtypes from the appropriate set".
        LayerChange::SetSubtype(subtype) => {
            let kept = (so_far.subtypes).without_types(t.subtypes(), subtype.card_type());
            so_far.subtypes = kept.with(t.subtypes(), subtype);
        }
        LayerChange::LoseCreatureTypes => {
            so_far.subtypes = so_far.subtypes.without_types(t.subtypes(), Types::CREATURE);
        }
        // see CR 205.3d: "An object can’t gain a subtype that doesn’t correspond to one of
        // that object’s types."
        LayerChange::AddEveryCreatureType => {
            if so_far
                .types
                .intersects(Types::CREATURE.union(Types::KINDRED))
            {
                so_far.subtypes = so_far.subtypes.with_every_creature_type();
            }
        }
        // see CR 205.3d, see CR 205.3i: every nonbasic land type on a land.
        LayerChange::AddEveryNonbasicLandType => {
            if so_far.types.intersects(Types::LAND) {
                so_far.subtypes = so_far.subtypes.with_every_nonbasic_land_type();
            }
        }
        // see CR 613.1e: "Layer 5: Color-changing effects are applied."
        LayerChange::SetColors(colors) => so_far.colors = colors,
        LayerChange::AddColors(colors) => so_far.colors = so_far.colors.union(colors),
        // See CR 613.1f: "Layer 6: Ability-adding effects, keyword counters, ability-removing
        // effects, and effects that say an object can’t have an ability are applied."
        LayerChange::AddKeywords(keys) => so_far.keywords = so_far.keywords.union(keys),
        LayerChange::LoseAllAbilities => so_far.keywords = vellum_card::Keywords::NONE,
        LayerChange::Control(_)
        | LayerChange::SetLandTypes(_)
        | LayerChange::AddEveryBasicLandType
        | LayerChange::AddEveryLandType
        | LayerChange::Grant(..)
        | LayerChange::GrantAbout { .. }
        | LayerChange::LoseNonManaAbilities
        | LayerChange::LoseLandTypes
        | LayerChange::LoseAbility(_)
        | LayerChange::LoseThisAbility(_)
        | LayerChange::LoseKeywords(_)
        | LayerChange::LoseProtectionFrom(_)
        | LayerChange::LoseProtection
        | LayerChange::LoseBandsWithOther
        | LayerChange::LoseWard
        | LayerChange::LoseLandwalk
        | LayerChange::ForbidKeywords(_)
        | LayerChange::DefinedPower(_)
        | LayerChange::DefinedToughness(_)
        | LayerChange::SetBasePt(..)
        | LayerChange::SetBasePower(_)
        | LayerChange::SetStickerPt(..)
        | LayerChange::SetBaseToughness(_)
        | LayerChange::ModifyPt(..)
        | LayerChange::SwitchPt
        | LayerChange::Read { .. }
        | LayerChange::DefinedPt(..)
        | LayerChange::AddProtection(_)
        | LayerChange::ProtectChosen { .. }
        | LayerChange::Protect { .. }
        | LayerChange::GrantEscape
        | LayerChange::GrantRetrace
        | LayerChange::GrantJumpStart
        | LayerChange::GrantBeamMeUp
        | LayerChange::GrantMiracle
        | LayerChange::GrantDredge
        | LayerChange::GrantMayhem
        | LayerChange::GrantFlashback
        | LayerChange::GrantToCards
        | LayerChange::GrantEncoreForManaValue
        | LayerChange::SetName(_)
        | LayerChange::Lend { .. }
        | LayerChange::LendCard { .. } => {
            unreachable!("the card table admits only changes of types, colors and keywords here")
        }
    }
}

/// Whether the effects that reach other zones could hold `change`: a change of card types,
/// supertypes, subtypes, colors or keywords, which [`State::elsewhere`] applies, or escape, which
/// [`State::escape_from`] reads. A land type's mana abilities (see CR 305.7) are none of these.
pub fn reaches<L: Layout>(change: LayerChange<L>) -> bool {
    matches!(
        change,
        LayerChange::AddTypes(_)
            | LayerChange::AddSupertypes(_)
            | LayerChange::RemoveSubtype(_)
            | LayerChange::RemoveTypes(_)
            | LayerChange::SetTypes(_)
            | LayerChange::AddSubtype(_)
            | LayerChange::SetSubtype(_)
            | LayerChange::LoseCreatureTypes
            | LayerChange::SetColors(_)
            | LayerChange::AddColors(_)
            | LayerChange::AddKeywords(_)
            | LayerChange::GrantEscape
            | LayerChange::GrantRetrace
            | LayerChange::GrantJumpStart
            | LayerChange::GrantBeamMeUp
            | LayerChange::GrantMiracle
            | LayerChange::GrantDredge
            | LayerChange::GrantMayhem
            | LayerChange::GrantFlashback
            | LayerChange::GrantToCards
            | LayerChange::GrantEncoreForManaValue
            | LayerChange::AddEveryCreatureType
            | LayerChange::AddEveryNonbasicLandType
            | LayerChange::LoseAllAbilities
            | LayerChange::ModifyPt(..)
    )
}
