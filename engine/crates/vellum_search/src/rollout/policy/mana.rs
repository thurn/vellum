//! The rollout policy and root guard for one-shot temporary mana: spells whose only effect
//! adds mana (such as rituals) and activated or mana abilities that sacrifice their source
//! or discard their controller's hand only to add mana.
//!
//! Temporary mana empties as each step and phase ends (CR 500.4). Spending a card or
//! discarding a hand for temporary mana is guarded unless visible game state offers a
//! follow-up spell, activated ability, or stack interaction that can use it before it
//! empties.

use vellum_engine::card::{
    Ability, AbilityKind, Behavior, CastingOption, Castings, CostAction, CostPart, Effect, Face,
    FaceIx, Keywords, ManaCost, ManaGain, ObjectAbility, TargetKind, Timing, Types,
};
use vellum_engine::{Layout, Opt, TurnStep, Zone, ZoneKey};

use super::{Policy, index_of};
use crate::bounded::Quantity as _;
use crate::values::CardInfo;

impl<L: Layout> Policy<'_, L> {
    /// Whether `opt` spends a card, sacrifices its source, or discards the deciding player's
    /// hand only to add temporary mana that no visible follow-up or response can spend
    /// before it empties.
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face an option casts, or the face up of a permanent"
    )]
    pub(crate) fn wastes_temporary_mana(&self, opt: Opt<L>) -> bool {
        match opt {
            Opt::Cast { slot, how } => {
                let (face, costs) = how.parts();
                let Some(card) = self.obs.card(slot) else {
                    return false;
                };
                let info = self.values.get(card);
                if info.one_shot_mana == 0 {
                    return false;
                }
                let f = self.t.def(card).face(face);
                self.wastes_cast_mana(slot, face, info, f, costs)
            }
            Opt::Activate {
                slot,
                ability: ObjectAbility::Own(i),
            } => {
                let Some(card) = self.obs.card(slot) else {
                    return false;
                };
                let info = self.values.get(card);
                let idx = i.get();
                if !info.one_shot_mana(idx) || self.obs.object(slot).face() != FaceIx::FRONT {
                    return false;
                }
                self.wastes_activate_mana(slot, card, idx)
            }
            _ => false,
        }
    }

    /// Cold check for a cast whose card has a [`CardInfo::one_shot_mana`] bit set.
    #[cold]
    #[inline(never)]
    pub(super) fn wastes_cast_mana(
        &self,
        slot: L::Slot,
        face: FaceIx,
        info: CardInfo,
        f: &Face,
        costs: Castings,
    ) -> bool {
        if face != FaceIx::FRONT {
            return false;
        }
        let Some(a) = f.spell_ability_with(costs) else {
            return false;
        };
        info.one_shot_mana(index_of(f, a)) && !self.can_spend_temporary_mana(slot, a, false, false)
    }

    /// Cold check for an activation whose card has [`CardInfo::one_shot_mana`] set for `i`. One whose
    /// cost takes the last of the player's life is wasted too.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads an ability by its place on the front face of a permanent"
    )]
    pub(super) fn wastes_activate_mana(&self, slot: L::Slot, card: L::Card, i: u8) -> bool {
        let a = &self.t.def(card).front().abilities[usize::from(i)];
        // Life paid as a cost leaves its player with none only by choice.
        let life = self.obs.player(self.me).life().quantity_i64();
        let is_lethal =
            |part: &CostPart| matches!(part, CostPart::Life(n) if life <= i64::from(*n));
        if a.cost().parts().iter().any(is_lethal) {
            return true;
        }
        let discards_hand = a.cost().discards_hand();
        let sacrifices_self = a.consumes_permanent();
        !self.can_spend_temporary_mana(slot, a, discards_hand, sacrifices_self)
    }

    /// Whether `a` has {X} in its cost and this seat has no mana to spare for X. It would be
    /// activated for X = 0, which does the least the ability can, and could be activated so again
    /// and again, as Illusionary Mask's would offer only cards that cost nothing each time.
    #[inline]
    pub(super) fn lacks_mana_for_x(&self, a: &vellum_engine::card::Ability) -> bool {
        let mana = a.cost().mana;
        mana.x > 0 && self.untapped_mana_sources(self.me) <= usize::from(mana.mana_value())
    }

    /// Whether the life that `a` of the permanent in `slot` costs, an amount worked out as it is
    /// activated, would leave this seat at five life or less.
    #[cold]
    #[inline(never)]
    pub(super) fn life_too_dear(&self, slot: L::Slot, a: &vellum_engine::card::Ability) -> bool {
        let cost = vellum_engine::life_cost_for_amount(self.obs.shown(), self.t, self.me, slot, a);
        cost > 0 && self.obs.player(self.me).life().quantity_i64() - i64::from(cost) <= 5
    }

    /// Whether the deciding player has any visible follow-up spell, activated ability, or
    /// stack interaction that could spend the temporary mana `ability` adds before it
    /// empties at the end of the current step or phase.
    #[allow(
        clippy::disallowed_methods,
        reason = "inspects printed faces and abilities of visible cards to find a mana sink"
    )]
    fn can_spend_temporary_mana(
        &self,
        source: L::Slot,
        ability: &Ability,
        discards_hand: bool,
        sacrifices_self: bool,
    ) -> bool {
        let colors = produced_colors(ability);
        let turn = self.obs.turn();
        let ours = turn.active() == self.me;
        let step = turn.step();
        let stack = self.obs.stack();
        let stack_empty = stack.is_empty();
        let sorcery_speed = ours
            && stack_empty
            && matches!(step, TurnStep::PrecombatMain | TurnStep::PostcombatMain);

        // If our own spell or ability is already on the stack (for example, a tutor or draw
        // spell we responded to, or a spell an opponent taxed), floating temporary mana can
        // pay for what follows or for a mana tax on resolution.
        if !stack_empty && stack.iter().any(|entry| entry.controller() == self.me) {
            return true;
        }

        // 1. Other cards in hand. If the cost discards the hand, only graveyard-castable or
        //    madness options and graveyard activated abilities remain usable after paying.
        if self
            .obs
            .zone(ZoneKey::Of(self.me, Zone::Hand))
            .any(|other| {
                if other == source {
                    return false;
                }
                let Some(card) = self.obs.card(other) else {
                    return false;
                };
                let def = self.t.def(card);
                let info = self.values.get(card);
                if discards_hand {
                    card_usable_after_discard(def, colors, sorcery_speed, ours, stack_empty)
                } else {
                    card_usable_from_hand(def, info, colors, sorcery_speed, ours, stack_empty)
                }
            })
        {
            return true;
        }

        // 2. Cards already in our graveyard that can be cast or activated from there.
        if self
            .obs
            .zone(ZoneKey::Of(self.me, Zone::Graveyard))
            .any(|other| {
                let Some(card) = self.obs.card(other) else {
                    return false;
                };
                card_usable_from_graveyard(
                    self.t.def(card),
                    colors,
                    sorcery_speed,
                    ours,
                    stack_empty,
                )
            })
        {
            return true;
        }

        // 3. Non-mana activated abilities on permanents we control.
        for &other in self.obs.battlefield() {
            if sacrifices_self && other == source {
                continue;
            }
            if self.obs.controller(other) != self.me {
                continue;
            }
            let o = self.obs.object(other);
            if o.face().is_face_down() {
                continue;
            }
            let Some(card) = self.obs.card(other) else {
                continue;
            };
            let info = self.values.get(card);
            let f = self.t.def(card).face(o.face());
            for (idx, a) in f.abilities.iter().enumerate() {
                let i = idx as u8;
                if a.kind() != AbilityKind::Activated
                    || !a.zones().contains(Zone::Battlefield)
                    || (o.face() == FaceIx::FRONT && (info.never(i) || info.one_shot_mana(i)))
                {
                    continue;
                }
                if !ability_timing_allows(a, sorcery_speed, ours) {
                    continue;
                }
                if a.cost().does(CostAction::Tap) && o.is_tapped() {
                    continue;
                }
                if stack_empty && requires_stack_target(a) {
                    continue;
                }
                if mana_helps_cost(colors, a.cost().mana) {
                    return true;
                }
            }
        }

        false
    }
}

/// The bitmask of [`vellum_engine::card::ManaColor`]s that `a` can produce.
fn produced_colors(a: &Ability) -> u8 {
    match a.body() {
        Behavior::Data(Effect::Mana(ManaGain::Choice { mana, .. })) => mana.colors,
        Behavior::Data(Effect::Mana(ManaGain::OfKind { kind, .. })) => 1 << kind.index(),
        Behavior::Data(Effect::Mana(
            ManaGain::Kept { color, .. } | ManaGain::KeptRestricted { color, .. },
        )) => 1 << color.index(),
        Behavior::Data(Effect::Mana(ManaGain::InAnyCombination { colors, .. })) => colors.0,
        Behavior::Data(Effect::Mana(ManaGain::OfOneColor { terms, .. })) => terms.colors.0,
        Behavior::Data(Effect::Mana(ManaGain::KeptInColors(mana))) => mana.colors.0,
        Behavior::Data(Effect::Mana(
            ManaGain::InAnyCombinationOf(_)
            | ManaGain::RestrictedCombination { .. }
            | ManaGain::KeptRestrictedCombination { .. },
        )) => 0b1_1111,
        _ => 0b11_1111,
    }
}

/// Whether mana of any color in `colors` can pay at least one symbol (or generic/{X}) of `cost`.
fn mana_helps_cost(colors: u8, cost: ManaCost) -> bool {
    if cost.is_empty() {
        return false;
    }
    if cost.generic > 0 || cost.x > 0 || !cost.hybrid.is_empty() {
        return true;
    }
    (0..6).any(|i| cost.symbols[i] > 0 && colors & (1 << i) != 0)
}

/// Whether `a` has a required target that only accepts a spell or ability on the stack.
fn requires_stack_target(a: &Ability) -> bool {
    a.targets().iter().any(|spec| {
        !spec.optional
            && (spec.count > 0 || spec.minimum > 0)
            && matches!(
                spec.kind,
                TargetKind::Spell
                    | TargetKind::Ability
                    | TargetKind::ActivatedAbility
                    | TargetKind::LoyaltyAbility
                    | TargetKind::TriggeredAbility
                    | TargetKind::SpellOrTriggeredAbility
                    | TargetKind::SpellOrAbility
            )
    })
}

fn face_timing_allows(f: &Face, sorcery_speed: bool) -> bool {
    sorcery_speed || f.types.intersects(Types::INSTANT) || f.keywords.intersects(Keywords::FLASH)
}

fn ability_timing_allows(a: &Ability, sorcery_speed: bool, ours: bool) -> bool {
    match a.timing() {
        Timing::Sorcery => sorcery_speed,
        Timing::YourTurn => ours,
        // The rollout does not use mana for an upkeep-only ability.
        Timing::YourUpkeep => false,
        Timing::Instant | Timing::AsInstant | Timing::AsCastable => true,
    }
}

fn card_usable_from_hand(
    def: &vellum_engine::card::CardDef,
    info: CardInfo,
    colors: u8,
    sorcery_speed: bool,
    ours: bool,
    stack_empty: bool,
) -> bool {
    for (fi, f) in def.faces.iter().enumerate() {
        if !f.types.intersects(Types::LAND) && face_timing_allows(f, sorcery_speed) {
            let spell_ability = f.spell_ability();
            let is_one_shot_mana =
                fi == 0 && spell_ability.is_some_and(|a| info.one_shot_mana(index_of(f, a)));
            let blocked_by_empty_stack =
                stack_empty && spell_ability.is_some_and(requires_stack_target);
            if !is_one_shot_mana && !blocked_by_empty_stack {
                if f.has_mana_cost && mana_helps_cost(colors, f.cost) {
                    return true;
                }
                if f.casting
                    .iter()
                    .any(|opt| !opt.from_graveyard() && mana_helps_cost(colors, opt.cost()))
                {
                    return true;
                }
            }
        }
        // Activated abilities usable from hand, such as mana-costing cycling or channel.
        for a in f.abilities {
            if a.kind() == AbilityKind::Activated
                && a.zones().contains(Zone::Hand)
                && ability_timing_allows(a, sorcery_speed, ours)
                && (!stack_empty || !requires_stack_target(a))
                && mana_helps_cost(colors, a.cost().mana)
            {
                return true;
            }
        }
    }
    false
}

fn card_usable_after_discard(
    def: &vellum_engine::card::CardDef,
    colors: u8,
    sorcery_speed: bool,
    ours: bool,
    stack_empty: bool,
) -> bool {
    if card_usable_from_graveyard(def, colors, sorcery_speed, ours, stack_empty) {
        return true;
    }
    // Madness can cast the discarded card immediately as it is discarded.
    def.faces.iter().any(|f| {
        let blocked = stack_empty && f.spell_ability().is_some_and(requires_stack_target);
        !blocked
            && f.casting
                .iter()
                .any(|opt| matches!(opt, CastingOption::Madness(c) | CastingOption::MadnessPaying { cost: c, .. } if mana_helps_cost(colors, *c)))
    })
}

fn card_usable_from_graveyard(
    def: &vellum_engine::card::CardDef,
    colors: u8,
    sorcery_speed: bool,
    ours: bool,
    stack_empty: bool,
) -> bool {
    for f in def.faces {
        if !f.types.intersects(Types::LAND) && face_timing_allows(f, sorcery_speed) {
            let blocked = stack_empty && f.spell_ability().is_some_and(requires_stack_target);
            if !blocked
                && f.casting.iter().any(|opt| {
                    opt.from_graveyard()
                        && (mana_helps_cost(colors, opt.cost())
                            || (matches!(
                                opt,
                                CastingOption::Retrace
                                    | CastingOption::FromGraveyard { .. }
                                    | CastingOption::FromGraveyardExiled { .. }
                            ) && f.has_mana_cost
                                && mana_helps_cost(colors, f.cost)))
                })
            {
                return true;
            }
        }
        for a in f.abilities {
            if a.kind() == AbilityKind::Activated
                && a.zones().contains(Zone::Graveyard)
                && ability_timing_allows(a, sorcery_speed, ours)
                && (!stack_empty || !requires_stack_target(a))
                && mana_helps_cost(colors, a.cost().mana)
            {
                return true;
            }
        }
    }
    false
}
