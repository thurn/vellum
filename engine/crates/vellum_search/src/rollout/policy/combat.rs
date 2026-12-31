//! Combat evaluation for rollout decisions.

use crate::bounded::Quantity as _;
use vellum_engine::card::{DamageSharePart, Keywords};
use vellum_engine::state::AttackTarget;
use vellum_engine::table::Capability;
use vellum_engine::{Choice, Decision, Layout, Opt, Seat, TurnStep};

use super::Policy;
use crate::rollout::Pick;
use crate::values::CardInfo;

impl<L: Layout> Policy<'_, L> {
    /// The score of activating ability `i` of the permanent in `slot` where a rule of its own
    /// decides it ([`CardInfo::scored_apart`]), or `None` where it is scored as any other. A
    /// return that protects its source is worth what it protects, an unattach waits until
    /// our creatures have attacked, as it would take an Equipment's bonus off one, and a
    /// throw is worth nothing without a permanent worth hitting.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads an ability by its place on the front face, which is up"
    )]
    pub(super) fn apart_worth(&self, slot: L::Slot, info: CardInfo, i: u8) -> Option<i32> {
        if info.bounce_to_protect(i) {
            return Some(self.bounce_protection_worth(slot));
        }
        if info.throws(i) {
            let ability = &self.t.def(self.obs.card(slot)?).front().abilities[usize::from(i)];
            return (!self.worth_throwing(slot, ability)).then_some(0);
        }
        (info.after_combat(i) && self.before_attacking()).then_some(0)
    }

    /// Whether it is our turn before attackers are declared and we control a creature that
    /// could attack now: untapped, with power, without defender ([`Self::defends`]), and not
    /// summoning sick unless it has haste. A
    /// spell that ends the turn waits until combat is over, for the game "skips straight to
    /// the cleanup step" ([CR 725.1c](https://yawgatog.com/resources/magic-rules/#R7251c))
    /// and the attack never happens. Day's Undoing cast in the first main phase by a player
    /// with two Dandâns ready to attack threw away eight damage.
    pub(super) fn before_attacking(&self) -> bool {
        let turn = self.obs.turn();
        if !self.on_turn()
            || !matches!(
                turn.step(),
                TurnStep::Upkeep
                    | TurnStep::Draw
                    | TurnStep::PrecombatMain
                    | TurnStep::BeginningOfCombat
            )
        {
            return false;
        }
        self.obs.battlefield().iter().any(|&slot| {
            let o = self.obs.object(slot);
            let keywords = self.obs.derived(slot).keywords;
            self.obs.controller(slot) == self.me
                && self.creature(slot)
                && !o.is_tapped()
                && self.assigns(slot) > 0
                && (!o.is_summoning_sick() || keywords.intersects(Keywords::HASTE))
                && !self.defends(slot)
        })
    }

    /// Whether the creature in `slot` has defender, so it can't attack
    /// ([CR 702.3b](https://yawgatog.com/resources/magic-rules/#R7023b)): "A creature with
    /// defender can't attack." Read only in a game with a card that has or grants defender,
    /// which sets [`Capability::CombatRequirements`].
    fn defends(&self, slot: L::Slot) -> bool {
        self.t.can(Capability::CombatRequirements)
            && vellum_engine::defender_stops(self.obs.shown(), self.t, slot)
    }

    /// Whether an attacking creature attacks a player, rather than a planeswalker, a battle or
    /// nothing.
    pub(crate) fn attacks_player(&self, attacker: L::Slot) -> bool {
        matches!(
            self.obs.attack_target(attacker),
            Some(AttackTarget::Player(_))
        )
    }

    /// Whether `blocker` could not block `attacker`, by evasion
    /// ([CR 702.9b](https://yawgatog.com/resources/magic-rules/#R7029b)): "A creature with
    /// flying can't be blocked except by creatures with flying and/or reach." Shadow, fear,
    /// intimidate, skulk and horsemanship are read only in a game with a card that has them.
    pub(crate) fn evades(&self, attacker: L::Slot, blocker: L::Slot) -> bool {
        let has = |slot: L::Slot, k: Keywords| self.obs.derived(slot).keywords.intersects(k);
        (has(attacker, Keywords::FLYING) && !has(blocker, Keywords::FLYING.union(Keywords::REACH)))
            || (self.t.can(Capability::Shadow)
                && !vellum_engine::shadow_lets_block(
                    self.obs.shown(),
                    self.t,
                    (
                        has(attacker, Keywords::SHADOW),
                        has(blocker, Keywords::SHADOW),
                    ),
                    blocker,
                ))
            || (has(attacker, Self::RESTRICTS_BLOCKERS)
                && self.t.can(Capability::CombatRequirements)
                && self.restricts_blocker(attacker, blocker))
    }

    /// The attacker's keywords [`Self::restricts_blocker`] reads.
    const RESTRICTS_BLOCKERS: Keywords = Keywords::FEAR
        .union(Keywords::INTIMIDATE)
        .union(Keywords::SKULK)
        .union(Keywords::HORSEMANSHIP);

    /// Whether the attacker's fear, intimidate, skulk or horsemanship keeps `blocker` from
    /// blocking it, as the rules engine's blocking restrictions say (see CR 702.36b,
    /// CR 702.13b, CR 702.118b, CR 702.31b): fear allows only artifact or black blockers,
    /// intimidate only artifact blockers or those sharing a color, skulk no blocker of greater
    /// power, and horsemanship only blockers with horsemanship.
    #[cold]
    #[inline(never)]
    fn restricts_blocker(&self, attacker: L::Slot, blocker: L::Slot) -> bool {
        use vellum_engine::card::{Colors, Types};
        let (a, b) = (self.obs.derived(attacker), self.obs.derived(blocker));
        let artifact = b.types.contains(Types::ARTIFACT);
        (a.keywords.contains(Keywords::FEAR) && !artifact && !b.colors.contains(Colors::BLACK))
            || (a.keywords.contains(Keywords::INTIMIDATE)
                && !artifact
                && !b.colors.intersects(a.colors))
            || (a.keywords.contains(Keywords::SKULK) && { b.power } > { a.power })
            || (a.keywords.contains(Keywords::HORSEMANSHIP)
                && !b.keywords.contains(Keywords::HORSEMANSHIP))
    }

    /// Whether the combat damage `by` assigns ([`Self::assigns`]) is at least the damage left
    /// to kill `slot`.
    pub(crate) fn kills(&self, by: L::Slot, slot: L::Slot) -> bool {
        self.assigns(by) >= self.left_to_kill(slot)
    }

    /// The damage left to kill `slot`: its toughness, or its power where a rule change says so
    /// ([`vellum_engine::lethal_total`]), less the damage marked on it.
    pub(crate) fn left_to_kill(&self, slot: L::Slot) -> i64 {
        let toughness = self.obs.derived(slot).toughness;
        vellum_engine::lethal_total(self.obs.shown(), self.t, slot, toughness)
            - self.obs.damage(slot).quantity_i64()
    }

    /// The combat damage the creature in `slot` assigns, which the deciding player can see:
    /// its power, or its toughness or nothing where a rule says so, never below 0
    /// ([`vellum_engine::assigned_combat_damage`]), so a board under "Each creature assigns combat
    /// damage equal to its toughness rather than its power." is not judged by power.
    fn assigns(&self, slot: L::Slot) -> i64 {
        vellum_engine::assigned_combat_damage(self.obs.shown(), self.t, slot).quantity_i64()
    }

    /// No untapped creature of an opponent that could block `attacker` would kill it, and
    /// it deals damage.
    pub(crate) fn safe_attack(&self, attacker: L::Slot) -> bool {
        self.assigns(attacker) > 0
            && !self.obs.battlefield().iter().any(|&b| {
                !self.ours(b)
                    && self.creature(b)
                    && !vellum_engine::tapped_bars_block(self.obs.shown(), self.t, b)
                    && !self.evades(attacker, b)
                    && self.kills(b, attacker)
            })
    }

    /// The attacker’s value as a score above passing, if it can attack safely.
    #[inline]
    pub(in crate::rollout) fn attack_score(&self, attacker: L::Slot) -> Option<i32> {
        self.safe_attack(attacker).then(|| 1 + self.value(attacker))
    }

    /// The score of attacking `walker`, against 0 for the player: its value, unless the
    /// attackers already declared at it deal all its loyalty. Damage dealt to a planeswalker
    /// removes that much loyalty
    /// ([CR 120.3c](https://yawgatog.com/resources/magic-rules/#R1203c)): "Damage dealt to
    /// a planeswalker causes that many loyalty counters to be removed from that
    /// planeswalker."
    pub(crate) fn walker_target(&self, walker: L::Slot, aimed: Option<L::Slot>) -> i32 {
        if self
            .obs
            .derived(walker)
            .types
            .contains(vellum_engine::card::Types::BATTLE)
        {
            return self.battle_target(walker, aimed);
        }
        let sent: i64 = self
            .obs
            .battlefield()
            .iter()
            .filter(|&&a| {
                let o = self.obs.object(a);
                self.ours(a) && o.attacked_planeswalker() == Some(walker)
            })
            .map(|&a| {
                let power = self.assigns(a);
                let mult = i64::try_from(self.obs.shown().multiplicity(a)).unwrap_or(i64::MAX);
                power.saturating_mul(mult)
            })
            .fold(0i64, i64::saturating_add);
        if sent < self.obs.object(walker).counters().loyalty.quantity_i64() {
            self.value(walker)
        } else {
            -1
        }
    }

    /// The score of attacking `battle` with `aimed`, the creature being declared, against 0 for
    /// the player, read as a planeswalker is ([`Self::walker_target`]): the battle's value
    /// when the attackers declared at it and `aimed` together remove its last defense counter
    /// (see CR 120.3h) and no untapped creature of the defending player could block `aimed`,
    /// and otherwise below the player. Defeating a Siege its controller attacks casts its back
    /// face, which the battle's value stands for.
    #[cold]
    #[inline(never)]
    fn battle_target(&self, battle: L::Slot, aimed: Option<L::Slot>) -> i32 {
        let power = |a: L::Slot| {
            let power = self.assigns(a);
            let mult = i64::try_from(self.obs.shown().multiplicity(a)).unwrap_or(i64::MAX);
            power.saturating_mul(mult)
        };
        let sent: i64 = self
            .obs
            .battlefield()
            .iter()
            .filter(|&&a| {
                self.ours(a) && self.obs.attack_target(a) == Some(AttackTarget::Battle(battle))
            })
            .map(|&a| power(a))
            .fold(0i64, i64::saturating_add);
        let Some(aimed) = aimed else {
            return -1;
        };
        let unblockable = !self.obs.battlefield().iter().any(|&b| {
            !self.ours(b)
                && self.creature(b)
                && !vellum_engine::tapped_bars_block(self.obs.shown(), self.t, b)
                && !self.evades(aimed, b)
        });
        let defense = self
            .obs
            .counters(battle)
            .get(vellum_engine::state::CounterKind::Defense)
            .quantity_i64();
        if unblockable && sent.saturating_add(power(aimed)) >= defense {
            self.value(battle).max(1)
        } else {
            -1
        }
    }

    /// The score of attacking the defending player `seat` of a game with several with
    /// `aimed`, the creature being declared, against a planeswalker's
    /// [`Self::walker_target`]: far above anything when our creatures that could connect deal
    /// at least `seat`'s life, else 0 for the opponent who threatens most
    /// ([`Self::leader`]) and below that for the others.
    #[cold]
    #[inline(never)]
    pub(crate) fn player_target(&self, seat: Seat, aimed: Option<L::Slot>) -> i32 {
        if self.reach(seat, aimed) >= self.obs.player(seat).life().quantity_i64() {
            1000
        } else if seat == self.leader() {
            0
        } else {
            -1
        }
    }

    /// The power of our creatures that could connect with `seat`: those attacking it, a
    /// teammate's included, `aimed`, and the untapped ones not attacking that could attack safely
    /// ([`Self::safe_attack`]) and have no defender ([`Self::defends`]).
    fn reach(&self, seat: Seat, aimed: Option<L::Slot>) -> i64 {
        self.obs
            .battlefield()
            .iter()
            .filter(|&&a| self.ours(a) && self.creature(a))
            .filter(|&&a| {
                let o = self.obs.object(a);
                Some(a) == aimed
                    || match o.attack_target() {
                        Some(AttackTarget::Player(p)) => p == seat,
                        Some(
                            AttackTarget::Planeswalker(_)
                            | AttackTarget::Battle(_)
                            | AttackTarget::Removed
                            | AttackTarget::RemovedPlaneswalker(_),
                        ) => false,
                        None => {
                            self.obs.controller(a) == self.me
                                && !o.is_tapped()
                                && !self.defends(a)
                                && self.safe_attack(a)
                        }
                    }
            })
            .map(|&a| {
                let power = self.assigns(a);
                let mult = i64::try_from(self.obs.shown().multiplicity(a)).unwrap_or(i64::MAX);
                power.saturating_mul(mult)
            })
            .fold(0i64, i64::saturating_add)
    }

    /// Whether `slot` is an opponent's creature attacking us or a planeswalker of ours: a
    /// player blocks only those (see CR 802.4a). An attacker whose planeswalker left combat
    /// attacks nobody and still counts.
    pub(crate) fn attacking(&self, slot: L::Slot) -> bool {
        !self.ours(slot)
            && self.obs.is_attacking(slot)
            && (self.obs.shown().defending_player(slot)).is_none_or(|p| p == self.me)
    }

    pub(crate) fn blocked(&self, attacker: L::Slot) -> bool {
        self.obs
            .battlefield()
            .iter()
            .any(|&b| self.obs.blocks(b, attacker))
    }

    /// The damage the attackers not yet blocked would deal us.
    pub(crate) fn unblocked_damage(&self) -> i64 {
        self.obs
            .battlefield()
            .iter()
            .filter(|&&a| self.attacking(a) && self.attacks_player(a) && !self.blocked(a))
            .map(|&a| {
                let power = self.assigns(a);
                let mult = i64::try_from(self.obs.shown().multiplicity(a)).unwrap_or(i64::MAX);
                power.saturating_mul(mult)
            })
            .fold(0i64, i64::saturating_add)
    }

    /// Whether the attackers not yet blocked would give us the poison counters we have left
    /// before ten lose the game (see CR 704.5c): each one's total toxic value
    /// (see CR 702.164b). A game with no card that has toxic never asks.
    #[cold]
    #[inline(never)]
    fn unblocked_poison_lethal(&self) -> bool {
        let s = self.obs.shown();
        let poison = s
            .player_counters_of(self.me, vellum_engine::state::CounterKind::Poison)
            .quantity_i64();
        let left = i64::from(vellum_engine::Format::CONSTRUCTED.losses().poison) - poison;
        let given: i64 = self
            .obs
            .battlefield()
            .iter()
            .filter(|&&a| self.attacking(a) && self.attacks_player(a) && !self.blocked(a))
            .map(|&a| {
                let toxic: i64 = s
                    .abilities(self.t, a)
                    .filter_map(|(_, ability)| ability.toxic_value())
                    .map(i64::from)
                    .sum();
                let mult = i64::try_from(s.multiplicity(a)).unwrap_or(i64::MAX);
                toxic.saturating_mul(mult)
            })
            .fold(0i64, i64::saturating_add);
        given > 0 && given >= left
    }

    /// The score of `blocker` blocking `attacker`, if it is a block worth making: killing it
    /// and surviving, trading up, surviving, or chumping when the damage would be lethal.
    pub(crate) fn block(&self, blocker: L::Slot, attacker: L::Slot) -> Option<i32> {
        // `blocked` reads the whole battlefield, so it is asked last.
        if !self.attacking(attacker) || self.evades(attacker, blocker) || self.blocked(attacker) {
            return None;
        }
        let (kill, die) = (self.kills(blocker, attacker), self.kills(attacker, blocker));
        let (va, vb) = (self.value(attacker), self.value(blocker));
        let power = crate::bounded::quantity(self.assigns(attacker));
        match (kill, die) {
            (true, false) => Some(300 + va),
            (true, true) if va >= vb => Some(200 + va - vb),
            (false, false) => Some(100 + power),
            _ if (self.unblocked_damage() >= self.obs.player(self.me).life().quantity_i64()
                || (self.t.can(Capability::DamageKeywords) && self.unblocked_poison_lethal()))
                && self.attacks_player(attacker) =>
            {
                // Above declining (0) at any blocker value, the cheapest blocker first.
                Some(20 + power - vb / 10)
            }
            _ => None,
        }
    }

    /// Whether to have the creatures a "you may have [first] fight [second]" is about fight:
    /// yes unless a creature of the deciding player's team would die and the other would survive, read
    /// from the power, toughness, marked damage and deathtouch of both, which the deciding
    /// player can see. A yes to every fight would throw a creature away into a bigger one.
    #[cold]
    #[inline(never)]
    pub(crate) fn fight_worth(&self, d: &Decision<L>) -> bool {
        let ours = |slot| self.ours(slot);
        let (Some(mine), Some(other)) = (
            d.about.filter(ours).one_per_stack().sole(),
            d.about.filter(|slot| !ours(slot)).one_per_stack().sole(),
        ) else {
            return true;
        };
        !self.fight_kills(other, mine) || self.fight_kills(mine, other)
    }

    /// Whether to be dealt the damage of a creature instead of it (`Purpose::MayTakeDamage`): only
    /// of one of our team's that the damage would kill, and only while it leaves us more than 5 life.
    pub(crate) fn takes_damage(&self, d: &Decision<L>) -> bool {
        let count = i64::from(d.prompt.count);
        let life = self.obs.player(self.me).life().quantity_i64();
        life - count > 5
            && d.about
                .one_per_stack()
                .sole()
                .is_some_and(|slot| self.ours(slot) && count >= self.left_to_kill(slot))
    }

    /// Whether the damage `by` deals in a fight is lethal to `slot`: its power, if more than 0,
    /// is at least the toughness `slot` has left, or `by` has deathtouch (see CR 702.2b).
    fn fight_kills(&self, by: L::Slot, slot: L::Slot) -> bool {
        let power = self.obs.derived(by).power.quantity_i64();
        power > 0
            && (self.obs.derived(by).keywords.contains(Keywords::DEATHTOUCH)
                || power >= self.left_to_kill(slot))
    }

    /// Which eligible creature to tap for an attacker's enlist cost (`Purpose::Enlist`):
    /// declines ("none") unless an eligible creature has power 2 or more and the defending
    /// player controls no untapped creature, in which case it enlists the highest-power
    /// eligible creature.
    #[cold]
    #[inline(never)]
    pub(in crate::rollout) fn enlist(
        &self,
        d: &Decision<L>,
        pick: &mut super::super::Pick<'_, '_>,
    ) -> vellum_engine::Choice {
        let defender = d
            .about
            .one_per_stack()
            .sole()
            .and_then(|attacker| self.obs.shown().defending_player(attacker));
        let defender_has_untapped = self.obs.battlefield().iter().any(|&slot| {
            Some(self.obs.controller(slot)) == defender
                && self.creature(slot)
                && !vellum_engine::tapped_bars_block(self.obs.shown(), self.t, slot)
        });
        pick.choose_fixed(d, |c| {
            if let Some(slot) = c.object() {
                if defender_has_untapped {
                    return Some(0);
                }
                let power = self.obs.derived(slot).power.quantity();
                Some(if power >= 2 { power } else { 0 })
            } else {
                Some(1)
            }
        })
    }

    /// How much of some damage a shield or a redirection applies to (`Purpose::DamageShare`): what
    /// keeps a creature of ours alive, if the most it can is enough, or all it can of damage that
    /// would kill us, and otherwise the least, which leaves the most for the damage asked about later.
    /// Of the damage of a source, all it can: the question doesn't say what that damages.
    #[cold]
    #[inline(never)]
    pub(in crate::rollout) fn share_of_limited(
        &self,
        d: &Decision<L>,
        pick: &mut Pick<'_, '_>,
    ) -> Choice {
        let count = i64::from(d.prompt.count);
        let offered = || {
            (0..d.len()).filter_map(|at| match d.candidates.option(Choice::at(at)) {
                Some(Opt::Number(n)) => Some(n.quantity_i64()),
                _ => None,
            })
        };
        let (least, most) = (offered().min().unwrap_or(0), offered().max().unwrap_or(0));
        let want = match d.prompt.damage_share_of() {
            Some((DamageSharePart::To, _)) if let Some(slot) = d.about.one_per_stack().sole() => {
                let saves = count - self.left_to_kill(slot) + 1;
                if saves <= most { saves } else { least }
            }
            Some((DamageSharePart::ToPlayer(player), _)) => {
                let life = self.obs.player(player).life().quantity_i64();
                if count >= life { most } else { least }
            }
            _ => most,
        };
        let want = want.clamp(least, most);
        pick.choose_fixed(d, |c| match c.option() {
            Some(Opt::Number(n)) => Some(i32::from(n.quantity_i64() == want)),
            _ => None,
        })
    }
}
