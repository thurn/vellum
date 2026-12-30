//! Our main phase: lands, spells and activated abilities with an empty stack.

use super::{Expert, MAJOR, MAP_TOKEN, REMOVAL, through};
use crate::bounded::Quantity as _;
use vellum_card_names::names;
use vellum_engine::card::{CastingOption, Castings, FaceIx, Keywords, ObjectAbility, Types};
use vellum_engine::sorting;
use vellum_engine::{Layout, Opt, Zone};

impl<L: Layout> Expert<'_, L> {
    pub(super) fn main(&self, o: Opt<L>, precombat: bool) -> i32 {
        match o {
            Opt::PlayLand(slot) | Opt::PlayLandFace { slot, .. } => self.land(slot, precombat),
            Opt::Cast { slot, how } => {
                let (face, costs) = how.parts();
                let v = self.main_cast(slot, face, costs, precombat);
                if v > 0 && self.spoils_tax_room(slot, face, costs) {
                    v.min(50)
                } else if v > 0 && !self.opp_can_counter() {
                    // A window the opponent cannot counter in is for our best threat first,
                    // ahead of removal that could wait.
                    let worth = self
                        .obs()
                        .card(slot)
                        .map_or(0, |c| i32::from(self.p.values.get(c).value));
                    let removal = self
                        .name(slot)
                        .is_some_and(|n| self.removal_score(slot, n, face, -1).is_some());
                    if worth >= MAJOR && !removal {
                        v.max(850 + worth)
                    } else {
                        v
                    }
                } else {
                    v
                }
            }
            Opt::Activate {
                slot,
                ability: ObjectAbility::Own(i),
            } => self.main_activate(slot, i.get(), precombat),
            // Crewing a Vehicle of ours: only for an attack that kills.
            Opt::Activate {
                slot,
                ability: ObjectAbility::Granted(_),
            } if precombat && self.crew_lethal(slot, 0) => 950,
            _ => 0,
        }
    }

    /// Whether crewing our Vehicle in `vehicle` (crew 5, as Swift Reconfiguration makes one),
    /// with summoning-sick creatures first and `extra` more power from a creature cast first,
    /// makes an attack that gets enough damage past the opponent's untapped creatures to
    /// kill.
    fn crew_lethal(&self, vehicle: L::Slot, extra: i32) -> bool {
        // Crewed already, it is a creature until end of turn.
        if self.has_type(vehicle, Types::CREATURE) {
            return false;
        }
        let power = |s: L::Slot| self.obs().derived(s).power.quantity_i64().max(0);
        let flies = |s: L::Slot| self.obs().derived(s).keywords.intersects(Keywords::FLYING);
        let sick = |s: L::Slot| self.obs().object(s).is_summoning_sick();
        let mut crew: Vec<L::Slot> = self
            .creatures(self.me())
            .filter(|&s| !self.tapped(s))
            .collect();
        // Summoning-sick creatures may crew; they could not attack anyway.
        sorting::by_key(&mut crew, |&s| (!sick(s), power(s)));
        let mut crewed = i64::from(extra);
        let mut attackers: Vec<(i64, bool, u64)> = Vec::new();
        for s in crew {
            let mult = self.obs().shown().multiplicity(s);
            let p = power(s);
            let used = if crewed < 5 && p > 0 {
                let need = u64::try_from((5 - crewed + p - 1) / p).unwrap_or(0);
                let u = need.min(mult);
                crewed =
                    crewed.saturating_add(i64::try_from(u).unwrap_or(i64::MAX).saturating_mul(p));
                u
            } else {
                0
            };
            if mult > used && !sick(s) {
                attackers.push((p, flies(s), mult - used));
            }
        }
        if crewed < 5 {
            return false;
        }
        attackers.push((
            power(vehicle),
            flies(vehicle),
            self.obs().shown().multiplicity(vehicle),
        ));
        let blockers: Vec<(bool, u64)> = self
            .creatures(self.opp())
            .filter(|&s| !self.tapped(s))
            .map(|s| (self.reaches(s), self.obs().shown().multiplicity(s)))
            .collect();
        through(attackers, blockers) >= self.obs().player(self.opp()).life().quantity_i64()
    }

    /// Our uncrewed Vehicle, if any: a creature of ours the opponent's Swift Reconfiguration
    /// made one.
    fn vehicle(&self) -> Option<L::Slot> {
        self.permanents(self.me()).find(|&s| {
            !self.has_type(s, Types::CREATURE)
                && self.obs().battlefield().iter().any(|&a| {
                    self.obs().object(a).attached_to() == Some(s)
                        && self.is(a, names::SWIFT_RECONFIGURATION)
                })
        })
    }

    /// Which land to play: one that enters untapped and makes the color we have less of,
    /// a tapped land when the mana wouldn't be used this turn, Strip Mine when it has a
    /// target, and a modal land face only when no other land is in hand.
    fn land(&self, slot: L::Slot, precombat: bool) -> i32 {
        let me = self.me();
        let lands = self.lands(me);
        // With lands enough, a looter out and nothing else in hand, a land is worth more in
        // hand, to discard.
        let looter = self.permanents(me).any(|s| {
            matches!(
                self.name(s),
                Some(
                    names::SPHINX_OF_FALSE_CONCLUSIONS
                        | names::JACE_VRYNS_PRODIGY
                        | names::MALCOLM_ALLURING_SCOUNDREL
                )
            )
        });
        let spells = self.hand(me).any(|s| !self.p.is_land(s));
        if lands >= 7 && looter && !spells {
            return 0;
        }
        // Our last card waits for Jace, Vryn's Prodigy's loot after combat, which would
        // otherwise have to discard the card it draws; then below the loot, but still played if
        // he does not loot.
        if self.hand(me).count() == 1 && self.can_loot() {
            return if precombat { 0 } else { 40 };
        }
        let base = 1000;
        match self.name(slot) {
            Some(names::SINK_INTO_STUPOR) => {
                let others = self.hand(me).any(|s| {
                    s != slot && !self.is(s, names::SINK_INTO_STUPOR) && self.p.is_land(s)
                });
                if others || lands >= 4 { 0 } else { base }
            }
            Some(names::SEACHROME_COAST) if lands <= 2 => base + 30,
            Some(names::SPARAS_HEADQUARTERS) => {
                if self.needs_land_mana() {
                    base + 1
                } else {
                    base + 40
                }
            }
            // Strip Mine is the land drop to strip with only once no other land would do.
            Some(names::STRIP_MINE) => {
                let others = self.hand(me).any(|s| {
                    s != slot && self.p.is_land(s) && !self.is(s, names::SINK_INTO_STUPOR)
                });
                if self.strip_worth(lands + 1) && (!others || lands >= 4) {
                    base + 35
                } else {
                    base - 20
                }
            }
            Some(names::TUNDRA) => base + 25,
            Some(names::PLAINS) => base + 10 + 5 * self.short_of(true),
            Some(names::ISLAND) => base + 10 + 5 * self.short_of(false),
            _ => base + 5,
        }
    }

    /// 1 when we have fewer sources of white (`white`) or blue than of the other.
    fn short_of(&self, white: bool) -> i32 {
        let (w, u) = self.sources();
        i32::from(if white { w < u } else { u <= w })
    }

    /// Whether a spell in hand costs exactly one more than we can make now, so that an
    /// untapped land drop would let us cast it.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn needs_land_mana(&self) -> bool {
        let mana = self.mana(self.me());
        self.hand(self.me()).any(|s| {
            self.obs().card(s).is_some_and(|c| {
                let f = self.p.t.def(c).front();
                !f.types.intersects(Types::LAND) && i32::from(f.cost.mana_value()) == mana + 1
            })
        })
    }

    /// Whether to strip a land: the opponent is short of lands, and we would keep at least
    /// two and not fall behind them, with `ours` lands counting Strip Mine.
    fn strip_worth(&self, ours: usize) -> bool {
        let theirs = self.lands(self.opp());
        // After the strip we keep `ours - 1` lands and they `theirs - 1`.
        (1..=3).contains(&theirs) && ours > 2 && ours >= theirs
    }

    /// Whether casting the card in `slot` first would leave a major threat in hand too little
    /// to pay for No More Lies ("Counter target spell unless its controller pays {3}") that
    /// it could pay for now, while the opponent has the mana for No More Lies up.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn spoils_tax_room(&self, slot: L::Slot, face: FaceIx, costs: Castings) -> bool {
        let (white, blue) = self.colors_up(self.opp());
        if self.sorcery_only_for_them()
            || white < 1
            || blue < 1
            || self.mana(self.opp()) < 2
            || self.seen(names::NO_MORE_LIES)
        {
            return false;
        }
        let Some(card) = self.obs().card(slot) else {
            return false;
        };
        if i32::from(self.p.values.get(card).value) >= MAJOR {
            return false;
        }
        let mana = self.mana(self.me());
        let left = self.mana_after(self.p.t.def(card).face(face), costs);
        self.hand(self.me()).any(|s| {
            s != slot
                && self.obs().card(s).is_some_and(|c| {
                    let f = self.p.t.def(c).front();
                    let cost = i32::from(f.cost.mana_value());
                    !f.types.intersects(Types::LAND)
                        && i32::from(self.p.values.get(c).value) >= MAJOR
                        && cost + 3 <= mana
                        && cost + 3 > left
                })
        })
    }

    /// Whether our Teferi, Time Raveler keeps the opponent to sorcery speed: "Each opponent
    /// can cast spells only any time they could cast a sorcery."
    fn sorcery_only_for_them(&self) -> bool {
        self.permanents(self.me())
            .any(|s| self.is(s, names::TEFERI_TIME_RAVELER))
    }

    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn main_cast(&self, slot: L::Slot, face: FaceIx, costs: Castings, precombat: bool) -> i32 {
        let Some(name) = self.name(slot) else {
            return 0;
        };
        let v = self.p.action(Opt::cast(slot, face, costs));
        let card = self.obs().card(slot).expect("a known card");
        let f = self.p.t.def(card).face(face);
        let flash = f.keywords.intersects(Keywords::FLASH) || f.types.intersects(Types::INSTANT);
        let sorcery_only = self.sorcery_only();
        if name == names::AANGS_ICEBERG && self.deadly_crypt().is_some() {
            return 1800;
        }
        // Jace, Telepath Unbound's −3 let us cast it this turn only, for loyalty already paid.
        if self.obs().object(slot).zone() == Zone::Graveyard && self.flashback(slot) {
            return 1500;
        }
        if let Some(v) = self.card_cast(slot, name, costs) {
            return v;
        }
        // Overloaded, a removal spell is a sweeper, weighed as the rollout policy does.
        let overloaded = costs
            .listed(f)
            .any(|o| o.kind() == Some(vellum_engine::card::CastingKind::Overload));
        if !overloaded && let Some(removal) = self.removal_score(slot, name, face, -1) {
            // Instant-speed removal waits for an attacker or the end step unless its target
            // is urgent, Jace, Telepath Unbound's −3 lets us cast it this turn only, or the
            // opponent could not counter it now.
            let flashback = self.obs().object(slot).zone() == Zone::Graveyard;
            let urgent = removal.0 >= MAJOR || removal.1 || flashback || !self.opp_can_counter();
            // Not with the counterspell's mana, short of a planeswalker or dying.
            let keeps = removal.1 || self.dying() || {
                let card = self.obs().card(slot).expect("a known card");
                self.keeps_counter_mana(i32::from(self.p.t.def(card).front().cost.mana_value()))
            };
            // Sink into Stupor's bounce goes after the removal that answers for good, which
            // then takes the target both want.
            let bounce = if name == names::SINK_INTO_STUPOR {
                40
            } else {
                0
            };
            return if (!flash || sorcery_only || urgent) && keeps {
                700 + removal.0 - bounce
            } else {
                0
            };
        }
        // Removal with nothing worth it waits.
        if (REMOVAL.contains(&name) && !overloaded) || v <= 0 {
            return 0;
        }
        // Subtlety's evoke is two cards for its enters ability, which answers only a spell.
        if costs
            .listed(f)
            .any(|o| matches!(o, CastingOption::Evoke { .. }))
        {
            return 0;
        }
        let creature = f.types.intersects(Types::CREATURE);
        // A creature that crews our Vehicle for a lethal attack comes down before combat.
        if precombat
            && creature
            && self
                .vehicle()
                .is_some_and(|v| self.crew_lethal(v, i32::from(f.power.unwrap_or(0))))
        {
            return 950;
        }
        // Sphinx and Malcolm wait for the opponent's turn, unless the opponent is tapped out
        // and can answer nothing now; instants always wait.
        // A blocker we will need, or one cast into an empty hand, is worth casting now too.
        let instant = f.types.intersects(Types::INSTANT);
        let now = !self.opp_can_counter() || self.dying() || self.hand(self.opp()).count() <= 1;
        if flash && !sorcery_only && (instant || !now) {
            return 0;
        }
        // Elite Spellbinder first, to see and tax the counterspell held for our threats.
        if name == names::ELITE_SPELLBINDER
            && self.opp_can_counter()
            && !self.hand(self.opp()).is_empty()
        {
            // Before the cheap spells that would spend the mana to pay for Mana Tithe.
            return 900;
        }
        if precombat && creature && name != names::ADELINE_RESPLENDENT_CATHAR && self.can_attack() {
            // Creatures come down after combat, giving nothing away before it.
            return 0;
        }
        let walker = f.types.intersects(Types::PLANESWALKER);
        // A major threat waits while they hold a counterspell we have seen and can cast it.
        if i32::from(self.p.values.get(card).value) >= MAJOR
            && self.counter_known(self.mana_after(f, costs))
        {
            return 0;
        }
        // Dead on board, blockers come first: ones that can block what is coming.
        let fliers = self
            .creatures(self.opp())
            .any(|s| self.obs().derived(s).keywords.intersects(Keywords::FLYING));
        let blocks = !fliers
            || f.keywords
                .intersects(Keywords::FLYING.union(Keywords::REACH));
        let v = if creature && blocks && self.dying() {
            900 + v
        } else if walker {
            500 + v
        } else {
            100 + v
        };
        self.hold_for_counter(slot, v)
    }

    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    fn main_activate(&self, slot: L::Slot, i: u8, precombat: bool) -> i32 {
        let o = self.obs().object(slot);
        let Some(card) = self.obs().card(slot) else {
            return 0;
        };
        let def = self.p.t.def(card);
        if o.zone() == Zone::Battlefield
            && self
                .obs()
                .derived(slot)
                .types
                .intersects(Types::PLANESWALKER)
        {
            return if self.walker_ability(slot) == Some(i) {
                800
            } else {
                0
            };
        }
        let a = &def.face(o.face()).abilities[usize::from(i)];
        match def.name {
            // "{T}, Sacrifice Strip Mine: Destroy target land."
            names::STRIP_MINE if !a.targets().is_empty() => {
                if self.strip_worth(self.lands(self.me())) {
                    900
                } else {
                    0
                }
            }
            // An explore is worth a mana only while the counterspell in hand stays castable.
            MAP_TOKEN if !precombat && self.keeps_counter_mana(1) => 40,
            names::JACE_VRYNS_PRODIGY | names::STAFF_OF_THE_STORYTELLER if !self.draw_safe(1) => 0,
            // A loot that flips him makes a planeswalker this turn, before combat too.
            names::JACE_VRYNS_PRODIGY if self.obs().graveyard(self.me()).len() >= 4 => 60,
            // Looting taps Jace through the opponent's turn: only when he isn't needed to block.
            names::JACE_VRYNS_PRODIGY if !precombat && self.threat_past(None) < self.life() => 45,
            names::STAFF_OF_THE_STORYTELLER if !precombat && self.keeps_counter_mana(1) => 30,
            _ => 0,
        }
    }
}
