//! Casting permissions and other ways a player can cast a card at priority.
//!
//! Implements: CR 702.102a, CR 702.138a, CR 702.81a

use crate::bitboard::Bitboard;
use crate::card::{
    CardDef, CastingOption, Castings, Face, FaceIx, KeyedGrants, ManaCost, OptionKind,
};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::keywords::flashback;
use crate::layout::Layout;
use crate::state::{Permitted, RuleKind, State, Zone, ZoneKey};
use crate::table::{Capabilities, Capability, GameTable};

use super::super::costs::{From, Only, option_sets};
use super::super::start;
use super::super::{commander, graveyard, land};
use super::{copies, library_top};

pub(super) mod added;
mod by_rule;
mod granted;
mod printed;

pub(super) use by_rule::{free_as_instant, free_at_instant_speed, free_by_rule};
use granted::Granted;
pub(in crate::casting) use granted::hit_granted;
pub use printed::only_aftermath_from_graveyard;
pub(in crate::casting) use printed::use_self_graveyard_permission;
use printed::{
    only_mayhem, printed_graveyard_sources, printed_graveyard_ways, self_graveyard_permission,
};

/// How `player` may cast one card now, apart from its face's own options: for free during a
/// resolution, under a flashback permission, under another permission or from their hand,
/// with escape or a printed flashback cost, and for free under a rule change
/// ([`Ways::may_be_free`]).
#[derive(Clone, Copy)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Each flag describes a separate condition checked when offering a cast"
)]
pub(super) struct Ways {
    /// Without escape, and so with or without the face's own alternative cost: from a hand or
    /// under a permission, or during a resolution.
    pub(super) plain: bool,
    /// With an alternative cost no face lists: free, or flashback's. Then the face's own
    /// alternative costs can't be paid (see CR 118.9a).
    pub(super) alternative: bool,
    /// Generic mana the casting permission adds to this face's cost, with what it has the
    /// caster pay rather than the mana cost.
    pub(super) increase: u8,
    /// The casting permission waives the mana cost (see CR 118.9), for nothing or for the
    /// generic mana in `increase`: one of the alternative
    /// costs `alternative` says is paid.
    pub(super) free: bool,
    /// With the escape an effect grants a card in a graveyard ([`Castings::ESCAPE`]).
    pub(super) granted_escape: bool,
    /// With the retrace an effect grants a card in a graveyard
    /// ([`Castings::GRANTED_RETRACE`]).
    pub(super) granted_retrace: bool,
    /// With the jump-start an effect grants an instant or sorcery card in a graveyard
    /// ([`vellum_card::KeyedGrant::JUMP_START`]).
    pub(super) granted_jump_start: bool,
    /// The keyed grants of the escapes resolved effects give the card, a bit for each number.
    pub(super) resolved_escapes: u8,
    /// With the beam me up an effect grants an instant or sorcery card in a graveyard, by its
    /// number among the game's grants ([`vellum_card::KeyedGrant::beam_me_up`]).
    pub(super) granted_beam_me_up: Option<u8>,
    /// With the mayhem an effect grants a card this player discarded this turn
    /// ([`Castings::GRANTED_MAYHEM`]).
    pub(super) granted_mayhem: bool,
    /// With the harmonize an effect gave a card in a graveyard
    /// ([`Castings::GRANTED_HARMONIZE`]).
    pub(super) granted_harmonize: bool,
    /// For the flashback costs with colored mana that effects give a card in a graveyard, a bit for
    /// each by its number among the game's grants ([`flashback::numbers`]).
    pub(super) granted_flashback: u8,
    /// The ways open now to pay what a permission asks for beside the other costs of spells cast
    /// from a graveyard or the top of a library ([`added::open`]).
    pub(super) added: added::Open,
    /// With an escape or flashback cost printed on a face of a card in a graveyard
    /// ([`CastingOption::from_graveyard`]).
    pub(super) printed_graveyard: bool,
    /// A plain cast must use a graveyard permission from the card or a permanent, or, of the
    /// top card of a library, a rule change that lets the caster cast it from there
    /// ([`Ways::permitted`]). No plain cast is permitted of a card in exile that may be cast only
    /// for life.
    graveyard: bool,
    /// Each face needs a permission lookup of its own ([`Ways::on_face`]): a permission from
    /// resolving an Adventure doesn't allow the back one (see [CR 716.3d]), and one for "instant
    /// and sorcery spells" allows only a face that is one.
    ///
    /// [CR 716.3d]: https://yawgatog.com/resources/magic-rules/#R7163d
    by_face: bool,
    /// Only for this alternative cost, as miracle's or madness's triggered ability offers the
    /// cast ([`super::super::costs::only_sets`]), instead of the plain ways.
    pub(super) only: Option<Only>,
}

/// `increase`, with the commander tax on the card in `slot` if `player` may cast it from the
/// command zone. An offer of the cast without paying its mana cost has the tax too, which is an
/// additional cost (see CR 903.8).
#[inline]
fn taxed<L: Layout>(s: &State<L>, player: Seat, slot: L::Slot, increase: u8) -> u8 {
    if s.has_command_zone_cards() && commander::castable(s, player, slot) {
        let tax = u8::try_from(commander::tax(s, slot)).unwrap_or(u8::MAX);
        increase.saturating_add(tax)
    } else {
        increase
    }
}

impl Ways {
    /// All candidates can share these ways when a cast is part of a resolving effect, or
    /// when priority has no permission or extra way to cast from a graveyard.
    pub(super) fn shared<L: Layout>(s: &State<L>, t: &GameTable, from: From) -> Option<Self> {
        match from {
            From::Resolution {
                free,
                only,
                instead,
                ..
            } => {
                // Each commander among the candidates has its own tax ([`Ways::of`]).
                (!s.has_command_zone_cards()).then(|| Self::plain(free, only).costing(instead))
            }
            From::Priority | From::PriorityFree => {
                // The effects are asked first: they are one test, and the grants are a search.
                let resolved_grant = || {
                    s.has_card_ability_effects()
                        && (t.keyed_grants().jump_start().is_some()
                            || t.keyed_grants().gives_escape())
                };
                (!s.reaches_elsewhere()
                    && !t.can_any(ELSEWHERE)
                    && !resolved_grant()
                    && !s.has_command_zone_cards()
                    && s.cast_permissions().next().is_none())
                .then(|| Self::plain(false, None))
            }
        }
    }

    /// These ways, with this much generic mana paid beside or rather than the mana cost.
    const fn costing(self, increase: u8) -> Self {
        Self { increase, ..self }
    }

    const fn plain(alternative: bool, only: Option<Only>) -> Self {
        Self {
            plain: only.is_none(),
            alternative,
            increase: 0,
            free: false,
            granted_escape: false,
            granted_retrace: false,
            granted_jump_start: false,
            resolved_escapes: 0,
            granted_beam_me_up: None,
            granted_mayhem: false,
            granted_harmonize: false,
            granted_flashback: 0,
            added: added::Open::NONE,
            printed_graveyard: false,
            graveyard: false,
            by_face: false,
            only,
        }
    }

    pub(super) fn of<L: Layout>(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        from: From,
    ) -> Ways {
        match from {
            From::Resolution {
                free,
                only,
                instead,
                ..
            } => Self::plain(free, only).costing(taxed(s, player, slot, instead)),
            From::Priority | From::PriorityFree => {
                let permission = start::permission(s, t, player, slot, FaceIx::FRONT);
                // CR 702.138a: escape "functions while the card with escape is in a player's
                // graveyard". A card in a shared graveyard is in each player's, so either may
                // cast it ([`State::holds`]).
                let granted_escape = s.reaches_elsewhere()
                    && rule_change::plays_as_held(s, t, player, slot)
                    && granted::has(s, t, player, slot, Granted::Escape);
                // CR 702.81a: "Retrace is a static ability that functions while the card with
                // retrace is in a player's graveyard."
                let granted_retrace = s.reaches_elsewhere()
                    && rule_change::plays_as_held(s, t, player, slot)
                    && granted::has(s, t, player, slot, Granted::Retrace);
                // See CR 702.133a: jump-start functions while the card is in a player's graveyard.
                let granted_jump_start = (s.reaches_elsewhere() || s.has_card_ability_effects())
                    && rule_change::plays_as_held(s, t, player, slot)
                    && granted::has(s, t, player, slot, Granted::JumpStart);
                let resolved_escapes = if s.has_card_ability_effects()
                    && rule_change::plays_as_held(s, t, player, slot)
                {
                    granted::resolved_escapes(s, t, slot)
                } else {
                    0
                };
                // See CR 702.196a: so does beam me up.
                let granted_beam_me_up = (s.reaches_elsewhere()
                    && rule_change::plays_as_held(s, t, player, slot))
                .then(|| granted::beam_me_up(s, t, slot))
                .flatten();
                let granted_mayhem = s.reaches_elsewhere()
                    && rule_change::plays_as_held(s, t, player, slot)
                    && granted::has(s, t, player, slot, Granted::Mayhem);
                let granted_harmonize =
                    t.can(Capability::GivesHarmonize) && start::harmonized(s, t, player, slot);
                let granted_flashback = flashback::numbers(s, t, player, slot);
                let library_top = permission.is_none()
                    && t.can(Capability::LibraryTop)
                    && s.object(slot).zone() == Zone::Library;
                let by_face = s.cast_permissions().any(|p| {
                    p.card.slot == slot
                        && rule_change::may_use(s, t, player, &p)
                        && p.terms.reads_face()
                });
                let zone = s.object(slot).zone();
                let (beside, exiled) = if !t.can(Capability::CastsExiled) || zone == Zone::Hand {
                    (false, false)
                } else if let Some(granted) = permission {
                    (false, granted.terms.is_for_life())
                } else if zone == Zone::Exile {
                    super::super::exiled::cast_checks(s, t, player, slot, by_face)
                } else {
                    (false, false)
                };
                let (graveyard, printed_graveyard) =
                    if t.can_either(Capability::CastsFromGraveyard, Capability::GraveyardCasts) {
                        graveyard_ways(s, t, player, slot, permission.is_none())
                    } else {
                        (false, false)
                    };
                let added = if graveyard || library_top || beside {
                    added::open(s, t, player, slot)
                } else {
                    added::Open::NONE
                };
                let foretold = permission.is_some_and(|p| p.terms.status.is_foretold());
                let increase = permission.map_or(0, |p| p.terms.generic());
                let increase = taxed(s, player, slot, increase);
                Ways {
                    plain: !foretold
                        && (!(granted_escape
                            || granted_retrace
                            || granted_jump_start
                            || resolved_escapes != 0
                            || granted_beam_me_up.is_some()
                            || granted_mayhem
                            || granted_harmonize
                            || granted_flashback != 0
                            || printed_graveyard)
                            || graveyard
                            || permission.is_some()
                            || s.object(slot).zone() == Zone::Hand),
                    alternative: permission
                        .is_some_and(|p| p.terms.is_flashback() || p.terms.waives_mana_cost()),
                    increase,
                    free: permission.is_some_and(|p| p.terms.waives_mana_cost()),
                    granted_escape,
                    granted_retrace,
                    granted_jump_start,
                    resolved_escapes,
                    granted_beam_me_up,
                    granted_mayhem,
                    granted_harmonize,
                    granted_flashback,
                    added,
                    printed_graveyard,
                    graveyard: graveyard || library_top || exiled,
                    by_face,
                    only: None,
                }
            }
        }
    }

    /// Whether a permission for some kinds of spell alone lets the card be cast face down as
    /// `down`, which is the spell the player would cast: it has no colors, so none for spells
    /// of one color or with three allows it (see CR 708.4).
    pub(super) fn allows_face_down<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        down: FaceIx,
    ) -> bool {
        !self.by_face || start::permission(s, t, player, slot, down).is_some()
    }

    /// These ways for casting the card in `slot` as its face `face`.
    #[inline]
    pub(super) fn on_face<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: FaceIx,
    ) -> Self {
        if self.by_face {
            self.permitted_on_face(s, t, player, slot, face)
        } else {
            self
        }
    }

    /// [`Ways::on_face`] where a permission allows one face and not another.
    #[cold]
    #[inline(never)]
    fn permitted_on_face<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: FaceIx,
    ) -> Self {
        let permission = start::permission(s, t, player, slot, face);
        let foretold = permission.is_some_and(|p| p.terms.status.is_foretold());
        Self {
            plain: (permission.is_some() || self.graveyard) && !foretold,
            alternative: permission
                .is_some_and(|p| p.terms.is_flashback() || p.terms.waives_mana_cost()),
            increase: permission.map_or(0, |p| p.terms.generic()),
            free: permission.is_some_and(|p| p.terms.waives_mana_cost()),
            ..self
        }
    }

    /// Whether any non-plain casting way (granted escape, retrace or mayhem, printed graveyard, or
    /// only one alternative cost) applies.
    #[inline]
    pub(super) fn has_extra(self) -> bool {
        self.casts_from_graveyard() | self.only.is_some()
    }

    /// Whether a way to cast the card from a graveyard that the face or an effect gives
    /// applies: escape, flashback, retrace, mayhem, harmonize or disturb.
    #[inline]
    pub(super) fn casts_from_graveyard(self) -> bool {
        let resolved_escape = self.resolved_escapes != 0;
        self.granted_escape
            | self.granted_retrace
            | self.granted_jump_start
            | resolved_escape
            | self.granted_beam_me_up.is_some()
            | self.granted_mayhem
            | self.granted_harmonize
            | self.added.any()
            | self.printed_graveyard
            || self.granted_flashback != 0
    }

    /// Whether the card may be cast only for its foretell cost
    /// ([`super::super::costs::foretold_sets`]), under a foretold card's permission. Only
    /// such a card has neither the plain way nor an extra one, which saves the casts of every
    /// other card a flag to read.
    #[inline]
    pub(super) fn foretold(self) -> bool {
        !self.plain && !self.has_extra()
    }

    /// Whether the plain way may also be taken without paying the mana cost, where a rule
    /// change in force lets the player cast the face so from where the card is
    /// ([`free_by_rule`]), as Omniscience does, or the permission does ([`super::free::free_by_permission`]):
    /// the plain way pays no other alternative cost.
    #[inline]
    pub(super) fn may_be_free(self) -> bool {
        self.plain && !self.alternative
    }

    /// Where a cast these ways is from: at priority, free if the permission waives the mana
    /// cost (see CR 118.9).
    #[inline]
    pub(super) fn from(self, from: From) -> From {
        if self.free && from == From::Priority {
            From::PriorityFree
        } else {
            from
        }
    }

    /// Whether a plain cast is allowed by this face or by a permanent's graveyard permission.
    /// A permanent's permission must accept the least value of X the spell can be cast with.
    /// The value chosen later is also held to that permission.
    pub(super) fn permitted<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        slot: L::Slot,
        face: &Face,
        costs: Castings,
    ) -> bool {
        !self.graveyard || graveyard_permits(s, t, player, slot, face, costs)
    }

    /// A card in hand can be cast for dash through its own alternative cost
    /// (see [CR 702.109a]): "You may cast this card by paying [cost] rather than its mana
    /// cost". Dash supplies no permission to cast from another zone.
    ///
    /// [CR 702.109a]: https://yawgatog.com/resources/magic-rules/#R702109a
    ///
    /// The casting options `face` may use and the mana each permission adds to them.
    pub(super) fn option_sets<'a>(
        self,
        face: &'a Face,
        grants: &'a KeyedGrants,
        in_own_hand: bool,
        meets_condition: &'a dyn Fn(&crate::card::Condition) -> bool,
    ) -> impl Iterator<Item = (Castings, u8, bool)> + 'a {
        let plain = self.plain.then(|| {
            option_sets::<false>(face, self.alternative, move || in_own_hand, meets_condition)
                .map(move |costs| (costs, self.increase, true))
        });
        let graveyard = self.graveyard_sets(face, grants, meets_condition);
        plain
            .into_iter()
            .flatten()
            .chain(graveyard.map(|costs| (costs, 0, false)))
    }

    /// Graveyard ways for this face. A printed escape, flashback, retrace or disturb cost is a
    /// face option; the granted escape cost uses [`Castings::ESCAPE`], and the granted retrace
    /// [`Castings::GRANTED_RETRACE`]. Granted mayhem, whose cost is the face's mana cost, uses
    /// [`Castings::GRANTED_MAYHEM`], and a face with no mana cost is not cast for it (see
    /// CR 118.6). Granted harmonize is the same, with [`Castings::GRANTED_HARMONIZE`].
    /// Each can be combined with the face's additional costs.
    ///
    /// Granted retrace pays the face's mana cost, or an alternative cost the face lists, as
    /// the retrace a face prints does (see CR 702.81a): "Casting a spell using its retrace
    /// ability follows the rules for paying additional costs in rules 601.2b and 601.2f-h."
    ///
    /// `meets_condition` reads a printed option's own condition for the caster, as mayhem's
    /// "as long as you discarded this card this turn" (see CR 702.187b).
    pub(super) fn graveyard_sets<'a>(
        self,
        face: &'a Face,
        grants: &'a KeyedGrants,
        meets_condition: &'a dyn Fn(&crate::card::Condition) -> bool,
    ) -> impl Iterator<Item = Castings> + 'a {
        // Granted escape is paid with the face's mana cost too, so a face without one is not cast for
        // it (see CR 118.6).
        let granted = (self.granted_escape && face.has_mana_cost).then(|| {
            option_sets::<false>(face, true, || false, |_| false).map(Castings::with_escape)
        });
        let retrace = self.granted_retrace.then(|| {
            option_sets::<false>(face, false, || false, meets_condition).map(Castings::with_retrace)
        });
        let jump_start = (self.granted_jump_start && face.is_instant_or_sorcery())
            .then(|| grants.jump_start())
            .flatten()
            .map(|number| {
                option_sets::<false>(face, false, || false, |_| false)
                    .map(move |costs| costs.with_keyed(number))
            });
        // Escape is an alternative cost (see CR 702.138a), so no other joins it.
        let escapes = (self.resolved_escapes != 0).then(|| {
            let given = (grants.iter()).filter(move |&(number, grant)| {
                self.resolved_escapes >> number & 1 != 0
                    && (face.has_mana_cost || !grant.is_printed_mana_cost())
            });
            given.flat_map(|(number, _)| {
                option_sets::<false>(face, true, || false, |_| false)
                    .map(move |costs| costs.with_keyed(number))
            })
        });
        // Beam me up is an alternative cost (see CR 702.196a), so no other joins it.
        let beam_me_up = (self.granted_beam_me_up)
            .filter(|_| granted::beams(face))
            .map(|number| {
                option_sets::<false>(face, true, || false, |_| false)
                    .map(move |costs| costs.with_keyed(number))
            });
        // Mayhem and harmonize are each an alternative cost (see CR 702.180a), so no other joins
        // it. A face with no mana cost has no cost to pay for either (see CR 118.6).
        let for_mana_cost = ((self.granted_mayhem | self.granted_harmonize) && face.has_mana_cost)
            .then(|| {
                option_sets::<false>(face, true, || false, |_| false).flat_map(move |costs| {
                    let mayhem = self.granted_mayhem.then(|| costs.with_mayhem());
                    let harmonize = self.granted_harmonize.then(|| costs.with_harmonize());
                    mayhem.into_iter().chain(harmonize)
                })
            });
        // Flashback is an alternative cost (see CR 702.34a), so no other joins it. It is paid rather
        // than the mana cost, so a face with none is cast for it too.
        let flashbacks = (self.granted_flashback != 0 && face.is_instant_or_sorcery())
            .then(|| granted::flashback_sets(face, self.granted_flashback));
        // What a permission asks for beside the other costs, each way to pay it a cast of its own.
        let added = self
            .added
            .any()
            .then(|| self.added.casts(face, grants, meets_condition));
        let printed = self
            .printed_graveyard
            .then(|| option_sets::<true>(face, false, || false, meets_condition));
        granted
            .into_iter()
            .flatten()
            .chain(retrace.into_iter().flatten())
            .chain(jump_start.into_iter().flatten())
            .chain(escapes.into_iter().flatten())
            .chain(beam_me_up.into_iter().flatten())
            .chain(for_mana_cost.into_iter().flatten())
            .chain(flashbacks.into_iter().flatten())
            .chain(added.into_iter().flatten())
            .chain(printed.into_iter().flatten())
    }
}

/// The ways a back face that its front's disturb lets be cast from a graveyard is cast: only
/// for the disturb cost, the one way that casts the card transformed (see [CR 702.146a]):
/// "'Disturb [cost]' means 'You may cast this card transformed from your graveyard by paying
/// [cost] rather than its mana cost.'" Out of line: only such a card comes here.
///
/// [CR 702.146a]: https://yawgatog.com/resources/magic-rules/#R702146a
#[cold]
#[inline(never)]
pub(super) fn disturbed(ways: Ways) -> Ways {
    Ways {
        plain: false,
        granted_escape: false,
        granted_retrace: false,
        granted_jump_start: false,
        granted_beam_me_up: None,
        granted_mayhem: false,
        granted_harmonize: false,
        granted_flashback: 0,
        added: added::Open::NONE,
        only: None,
        by_face: false,
        ..ways
    }
}

/// Whether the face's own permission to cast it from its graveyard using the casting option of
/// kind `kind` ("You may cast this card from your graveyard using its blitz ability.") is what
/// a cast for that option relies on; notes the permission as done ([`crate::coverage`]).
pub(in crate::casting) fn uses_self_cast_permission(face: &Face, kind: OptionKind) -> bool {
    let permission = face.abilities.iter().find(|a| {
        a.self_cast_using()
            .is_some_and(|(zone, option)| zone == Zone::Graveyard && option == kind)
    });
    if cfg!(debug_assertions)
        && let Some(ability) = permission
    {
        crate::coverage::hit(ability);
    }
    permission.is_some()
}

/// Which graveyard permissions this card may use: a permanent's or rule change's permission, a
/// printed alternative cost, or its own static ability. Printed costs and self-cast abilities
/// require the caster's graveyard.
#[cold]
#[inline(never)]
fn graveyard_ways<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    needs_permission: bool,
) -> (bool, bool) {
    match s.object(slot).zone() {
        Zone::Graveyard => {}
        // Only a permanent's permission lets a card be cast from there without an effect's.
        Zone::Outside => return (needs_permission, false),
        Zone::Library
        | Zone::Hand
        | Zone::Battlefield
        | Zone::Exile
        | Zone::Stack
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Command
        | Zone::Ante => return (false, false),
    }
    let permanent = needs_permission && t.can(Capability::CastsFromGraveyard);
    if !rule_change::plays_as_held(s, t, player, slot) || !t.can(Capability::GraveyardCasts) {
        return (permanent, false);
    }
    let (cost, self_cast) = printed_graveyard_ways(s, t, slot);
    (permanent || needs_permission && self_cast, cost)
}

#[cold]
#[inline(never)]
fn graveyard_permits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    if s.object(slot).zone() == Zone::Library {
        return library_top::permits(s, t, player, slot, face, false);
    }
    // As the permanent that exiled the card says: some spells for their own costs, every spell
    // but only for nothing ([`super::super::exiled::gives_free`]), or only for
    // life equal to the spell's mana value ([`super::super::exiled::asks_life`]), casts that
    // [`library_top::life_options`] lists.
    if s.object(slot).zone() == Zone::Exile {
        return super::super::exiled::permits(s, t, player, slot, face, costs);
    }
    if s.object(slot).zone() == Zone::Outside {
        return graveyard::outside::permits(s, t, player, face);
    }
    (t.can(Capability::GraveyardCasts)
        && rule_change::plays_as_held(s, t, player, slot)
        && self_graveyard_permission(s, t, player, slot, face).is_some())
        || (t.can(Capability::CastsFromGraveyard)
            && graveyard::permits(
                s,
                t,
                player,
                slot,
                face,
                costs,
                graveyard::least_x(s, t, player, face, costs),
            ))
}

/// A player announces fuse during casting. [CR 702.102a]: "If a player casts a split card
/// with fuse from their hand, the player may choose to cast both halves of that split card
/// rather than choose one half."
/// The source zone, rather than the way a cast is paid for, determines whether fuse applies.
///
/// [CR 702.102a]: https://yawgatog.com/resources/magic-rules/#R702102a
#[allow(
    clippy::disallowed_methods,
    reason = "fuse is printed on the combined face"
)]
pub(super) fn can_fuse<L: Layout>(
    s: &State<L>,
    def: &CardDef,
    player: Seat,
    slot: L::Slot,
) -> bool {
    def.shape.has_fuse() && {
        let object = s.object(slot);
        object.zone() == Zone::Hand
            && object.owner() == Some(player)
            && matches!(def.face(FaceIx::FUSED).casting, [CastingOption::Fuse])
    }
}

/// The cards `player` can cast at priority: their hand, the cards a permission names, the
/// cards in their graveyard that have escape or a printed flashback cost, while they control a
/// permanent that lets them cast from their graveyard the cards there, and their commanders in
/// the command zone. Only a game with a permission that can
/// apply to a card in a graveyard scans that zone.
#[inline]
pub(super) fn cast_sources<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let mut cards = s.zone(ZoneKey::Of(player, Zone::Hand));
    for p in s.cast_permissions() {
        if rule_change::may_use(s, t, player, &p)
            && p.terms
                .available(s.turn(), || super::super::timing::sorcery_timing(s, player))
            && super::super::start::permission_met(s, t, &p)
        {
            cards.insert(p.card.slot);
        }
    }
    if s.reaches_elsewhere() || s.has_card_ability_effects() {
        cards |= granted::sources(s, t, player);
    }
    if t.can_any(ELSEWHERE) {
        cards |= graveyard_sources(s, t, player);
    }
    if s.has_command_zone_cards() {
        cards |= commander::sources(s, player);
    }
    cards
}

/// Whether the permission `p` allows a face of its card: one for "instant and sorcery spells"
/// allows none of an ordinary creature card.
fn permits_a_face<L: Layout>(s: &State<L>, t: &GameTable, p: &Permitted<L>) -> bool {
    let slot = p.card.slot;
    !p.terms.reads_face()
        || s.card_def(t, slot).is_some_and(|def| {
            def.face_ixs()
                .any(|face| super::super::permit::allows_face(s, t, &p.terms, slot, face))
        })
}

/// The capabilities of a game whose players may cast cards from a graveyard, the top of a library,
/// an opponent's hand or among the cards a permanent exiled at priority, which [`cast_sources`] and [`Ways::shared`] test in one AND.
const ELSEWHERE: Capabilities = Capabilities::any_of([
    Capability::CastsFromGraveyard,
    Capability::GraveyardCasts,
    Capability::LibraryTop,
    Capability::CastsExiled,
    Capability::PlaysFromTheirHand,
]);

/// The cards in `player`'s graveyard that could be cast for their printed escape or
/// flashback cost, their own static ability, or a permanent's permission, the top card of
/// their library if a rule change lets them cast it, the cards of an opponent's hand that an effect
/// lets them cast, the cards outside the game that a permanent lets them cast, and the cards a
/// permanent that exiled them lets the player cast.
#[cold]
#[inline(never)]
fn graveyard_sources<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    let mut cards = Bitboard::EMPTY;
    if t.can(Capability::CastsFromGraveyard) {
        cards |= graveyard::sources(s, t, player) | graveyard::outside::sources(s, t, player);
        if super::window::open(s, t, player) {
            cards |= graveyard::keyed::sources(s, t, player);
        }
    }
    if t.can(Capability::GraveyardCasts) {
        cards |= printed_graveyard_sources(s, t, player);
    }
    if !t.rules_of(RuleKind::CastFromLibraryTop).is_empty() {
        cards |= library_top::source(s, t, player);
    }
    if !t.rules_of(RuleKind::PlayOpponentLibraryTop).is_empty() {
        cards |= super::their_library::spells(s, t, player);
    }
    if t.can(Capability::PlaysFromTheirHand) {
        cards |= super::their_hand::spells(s, t, player);
    }
    cards | super::super::exiled::spells_in_exile(s, t, player)
}

/// The cards in `player`'s graveyard that they have permission to play, regardless of timing
/// and costs. This includes spells with a granted or printed casting permission, spells
/// covered by a permanent's unused permission, and lands covered by a land-play rule
/// (see [CR 116.2a]: "To play a land, a player puts that land onto the battlefield from
/// the zone it was in (usually that player's hand)."). The table shows these cards
/// alongside their player's hand. Only the
/// player's own permissions count: a card in a graveyard is cast only where a rule or an
/// effect allows it (see [CR 601.3]): "A player can begin to cast a spell only if a rule or
/// effect allows that player to cast it". Flashback lets its owner cast the card "from your
/// graveyard" (see [CR 702.34a]), and escape "functions while the card with escape is in a
/// player's graveyard" (see [CR 702.138a]).
///
/// [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
/// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
/// [CR 702.138a]: https://yawgatog.com/resources/magic-rules/#R702138a
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub fn castable_from_graveyard<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    let graveyard = rule_change::graveyard_to_play(s, t, player);
    let mut cards = Bitboard::EMPTY;
    for p in s.cast_permissions() {
        if rule_change::may_use(s, t, player, &p)
            && graveyard.contains(p.card.slot)
            && p.terms.available_on(s.turn())
            && super::super::start::permission_met(s, t, &p)
            && permits_a_face(s, t, &p)
        {
            cards.insert(p.card.slot);
        }
    }
    if s.reaches_elsewhere() || s.has_card_ability_effects() {
        cards |= granted::sources(s, t, player);
    }
    if t.can(Capability::GraveyardCasts) {
        cards |= printed_graveyard_sources(s, t, player);
    }
    if t.can(Capability::CastsFromGraveyard) {
        cards |= graveyard::sources(s, t, player).filter(|slot| {
            copies::castable_def(s, t, slot, From::Priority).is_some_and(|def| {
                def.face_ixs().any(|f| {
                    let face = def.face(f);
                    // A land is never cast (see CR 305.9), though a filter may accept its face.
                    face.playable()
                        && !face.types.contains(crate::card::Types::LAND)
                        && graveyard::allows(s, t, player, slot, face, 0)
                })
            })
        });
    }
    if !t.rules_of(RuleKind::GraveyardKeyed).is_empty() {
        cards |= graveyard::keyed::sources(s, t, player);
    }
    if !t.rules_of(RuleKind::CantCastFromZone).is_empty() {
        cards = cards.filter(|slot| {
            copies::castable_def(s, t, slot, From::Priority).is_some_and(|def| {
                def.face_ixs().any(|index| {
                    let face = def.face(index);
                    face.playable()
                        && !rule_change::prohibits_cast_from_zone(s, t, player, slot, face)
                })
            })
        });
    }
    if !t.rules_of(RuleKind::PlayLandsFrom).is_empty() {
        cards |= land::rule_lands(s, t, player, None) & graveyard;
    }
    if t.changes_land_plays() {
        // Those a permanent lets them play from another player's graveyard too, but not those outside
        // the game.
        cards |= land::self_permitted_lands(s, t, player)
            .filter(|slot| s.object(slot).zone() == Zone::Graveyard);
    }
    cards
}

/// The face and the mayhem cost that the card in `slot` of a graveyard would be cast for by the
/// player who discarded it this turn, when they may cast it now and mayhem is the only way
/// (see CR 702.187b). A permission or an effect that lets them cast it otherwise is another
/// way. Only a game with [`Capability::Mayhem`] comes here.
#[cold]
#[inline(never)]
pub(in crate::casting) fn only_for_mayhem<'t, L: Layout>(
    s: &State<L>,
    t: &'t GameTable,
    slot: L::Slot,
) -> Option<(Seat, &'t Face, ManaCost)> {
    let player = s.discarded_this_turn_by(slot)?;
    let granted = |granted| {
        (s.reaches_elsewhere() || s.has_card_ability_effects())
            && granted::has(s, t, player, slot, granted)
    };
    let (face, cost) = only_mayhem(s, t, slot, granted(Granted::Mayhem))?;
    let otherwise = s
        .cast_permissions()
        .any(|p| rule_change::may_use(s, t, player, &p) && p.card.slot == slot)
        || granted(Granted::Escape)
        || granted::resolved_escapes(s, t, slot) != 0
        || granted(Granted::Retrace)
        || granted(Granted::JumpStart)
        || granted(Granted::BeamMeUp)
        || flashback::granted_cost(s, t, player, slot).is_some()
        || t.can(Capability::CastsFromGraveyard)
            && graveyard::sources(s, t, player).contains(slot)
            && graveyard::allows(s, t, player, slot, face, 0);
    (!otherwise && castable_from_graveyard(s, t, player).contains(slot))
        .then_some((player, face, cost))
}
