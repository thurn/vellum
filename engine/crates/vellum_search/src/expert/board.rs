//! What the expert reads from the board: who controls what, the mana and colors each player
//! has up, and the counterspells it has seen.

use super::{Expert, REMOVAL};
use crate::bounded::Quantity as _;
use crate::rollout::best;
use vellum_card_names::names;
use vellum_engine::card::{CastingKind, ManaColor, OneAtATime, Purpose, Types};
use vellum_engine::{Bitboard, Choice, Decision, Layout, Seat, Zone, ZoneKey};

impl<L: Layout> Expert<'_, L> {
    /// Whether the creature card in `slot`, flashed in, could block one of `attackers` worth
    /// blocking and kill it or survive: flying lets it block any of them.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn good_block(&self, slot: L::Slot, attackers: &[L::Slot]) -> bool {
        let Some(card) = self.obs().card(slot) else {
            return false;
        };
        let f = self.p.t.def(card).front();
        let (power, toughness) = (f.power.unwrap_or(0), f.toughness.unwrap_or(0));
        attackers.iter().any(|&a| {
            let d = self.obs().derived(a);
            let total = vellum_engine::lethal_total(self.obs().shown(), self.p.t, a, d.toughness);
            let left = total - self.obs().object(a).damage().quantity_i64();
            self.value(a) >= 20
                && (i64::from(power) >= left || d.power.quantity_i64() < i64::from(toughness))
        })
    }

    /// The name of the card in a slot, if known.
    pub(super) fn name(&self, slot: L::Slot) -> Option<&'static str> {
        self.obs().card(slot).map(|c| self.p.t.def(c).name)
    }

    pub(super) fn is(&self, slot: L::Slot, name: &str) -> bool {
        self.name(slot) == Some(name)
    }

    pub(super) fn permanents(&self, controller: Seat) -> impl Iterator<Item = L::Slot> + '_ {
        let obs = self.obs();
        OneAtATime(
            obs.battlefield()
                .iter()
                .copied()
                .filter(move |&s| obs.controller(s) == controller),
        )
    }

    /// Whether a permanent has one of `types`; false for anything not on the battlefield.
    pub(super) fn has_type(&self, slot: L::Slot, types: Types) -> bool {
        self.obs().object(slot).zone() == Zone::Battlefield
            && self.obs().derived(slot).types.intersects(types)
    }

    pub(super) fn creatures(&self, controller: Seat) -> impl Iterator<Item = L::Slot> + '_ {
        OneAtATime(
            self.permanents(controller)
                .filter(|&s| self.has_type(s, Types::CREATURE)),
        )
    }

    pub(super) fn tapped(&self, slot: L::Slot) -> bool {
        self.obs().object(slot).is_tapped()
    }

    pub(super) fn lands(&self, controller: Seat) -> usize {
        self.tokens(
            self.permanents(controller)
                .filter(|&s| self.has_type(s, Types::LAND)),
        )
    }

    /// How many permanents `slots` hold, each token of a stack counted.
    pub(super) fn tokens(&self, slots: impl Iterator<Item = L::Slot>) -> usize {
        slots
            .map(|s| usize::try_from(self.obs().shown().multiplicity(s)).unwrap_or(usize::MAX))
            .fold(0usize, usize::saturating_add)
    }

    /// The mana a player could still make: their pool, an untapped land's one, and an
    /// untapped Mana Crypt's two.
    pub(super) fn mana(&self, who: Seat) -> i32 {
        let pool: i64 = self
            .obs()
            .player(who)
            .mana()
            .amounts()
            .iter()
            .map(|&m| m.quantity_i64())
            .fold(0i64, i64::saturating_add);
        let sources: i64 = self
            .permanents(who)
            .filter(|&s| !self.tapped(s))
            .map(|s| {
                let per = if self.is(s, names::MANA_CRYPT) {
                    2i64
                } else {
                    i64::from(self.has_type(s, Types::LAND))
                };
                let mult = i64::try_from(self.obs().shown().multiplicity(s)).unwrap_or(i64::MAX);
                per.saturating_mul(mult)
            })
            .fold(0i64, i64::saturating_add);
        crate::bounded::quantity(pool.saturating_add(sources))
    }

    /// Whether the opponent could counter a spell now: the colors for Mana Drain or No More
    /// Lies, or a white mana for a Mana Tithe we have not seen.
    pub(super) fn opp_can_counter(&self) -> bool {
        let mana = self.mana(self.opp());
        let (white, blue) = self.colors_up(self.opp());
        // Mana Drain is {U}{U}, No More Lies {W}{U}, Mana Tithe {W}.
        // Counterspell is {U}{U}, Reprieve {1}{W}.
        blue >= 2
            || (blue >= 1 && white >= 1 && mana >= 2)
            || (white >= 1 && mana >= 2 && self.in_their_deck(names::REPRIEVE))
            || (white >= 1
                && self.in_their_deck(names::MANA_TITHE)
                && !self.seen(names::MANA_TITHE))
    }

    /// Whether the deck the opponent draws from holds a card named `name`: their own, or in
    /// the shared-deck format the shared one, which the table lists as the first player's
    /// deck, the second player's being empty.
    pub(super) fn in_their_deck(&self, name: &str) -> bool {
        let seat = if self.obs().shares_zones() {
            Seat::P0
        } else {
            self.opp()
        };
        self.p
            .t
            .deck::<L::Card>(seat)
            .any(|c| self.p.t.def(c).name == name)
    }

    /// Whether the opponent could win by drawing from an empty library: they control a Jace,
    /// Wielder of Mysteries, or one is in their deck and not yet in their graveyard or exile,
    /// so that milling them may hand them the game.
    pub(super) fn their_jace_live(&self) -> bool {
        let opp = self.opp();
        let gone = (self.obs().zone(ZoneKey::Of(opp, Zone::Graveyard))
            | self.obs().zone(ZoneKey::Of(opp, Zone::Exile)))
        .any(|s| self.is(s, names::JACE_WIELDER_OF_MYSTERIES));
        self.p.wins_from_empty(opp)
            || (self.in_their_deck(names::JACE_WIELDER_OF_MYSTERIES) && !gone)
    }

    /// How many of a player's untapped sources make white, and how many blue (a dual land
    /// counts for both); floating mana counts too.
    pub(super) fn colors_up(&self, who: Seat) -> (i32, i32) {
        let pool = self.obs().player(who).mana();
        let mut white = pool[ManaColor::White].quantity_i64();
        let mut blue = pool[ManaColor::Blue].quantity_i64();
        for s in self.permanents(who).filter(|&s| !self.tapped(s)) {
            let (w, u) = self.makes(s);
            let mult = i64::try_from(self.obs().shown().multiplicity(s)).unwrap_or(i64::MAX);
            if w {
                white = white.saturating_add(mult);
            }
            if u {
                blue = blue.saturating_add(mult);
            }
        }
        (
            i32::try_from(white).unwrap_or(i32::MAX),
            i32::try_from(blue).unwrap_or(i32::MAX),
        )
    }

    /// Whether the land in `slot` makes white, and whether blue: Soporific Springs is Sink
    /// into Stupor's back face.
    pub(super) fn makes(&self, slot: L::Slot) -> (bool, bool) {
        match self.name(slot) {
            Some(names::PLAINS) => (true, false),
            Some(names::ISLAND | names::SINK_INTO_STUPOR) => (false, true),
            // Floodfarm Verge makes {U} only with an Island or Plains out, as it nearly
            // always has.
            Some(
                names::TUNDRA
                | names::SEACHROME_COAST
                | names::SPARAS_HEADQUARTERS
                | names::FLOODFARM_VERGE,
            ) => (true, true),
            _ => (false, false),
        }
    }

    /// Whether the opponent's creatures could kill us next turn past our blockers.
    pub(super) fn dying(&self) -> bool {
        // At 10 life or less, losing one blocker to removal is as good as losing the game.
        self.threat_past(None) >= self.life()
            || (self.life() <= 10 && self.threat_past_fewer(None, 1) >= self.life())
    }

    pub(super) fn life(&self) -> i64 {
        self.obs().player(self.me()).life().quantity_i64()
    }

    pub(super) fn hand(&self, who: Seat) -> Bitboard<L::Slot> {
        self.obs().zone(ZoneKey::Of(who, Zone::Hand))
    }

    /// How many cards `who` holds.
    pub(super) fn hand_size(&self, who: Seat) -> u32 {
        self.obs().shown().unstacked(self.hand(who)).count()
    }

    /// Our own Mana Crypt, when its next lost flip (3 damage, half the time) would kill us.
    pub(super) fn deadly_crypt(&self) -> Option<L::Slot> {
        // The attack that kills us for certain comes first.
        if self.life() > 3 || self.dying() {
            return None;
        }
        self.permanents(self.me())
            .find(|&s| self.is(s, names::MANA_CRYPT))
    }

    /// Whether a permanent is an Overlord cast for impending, not yet a creature.
    pub(super) fn impending(&self, slot: L::Slot) -> bool {
        self.obs().memos(slot).paid(CastingKind::Impending)
    }

    /// Whether a counterspell we have seen in the opponent's hand (Thundertrap Trainer and
    /// Elite Spellbinder show them) is one they have the mana for: Mana Drain or No More Lies.
    /// `left` is the mana we would have left to pay No More Lies's {3} with.
    pub(super) fn counter_known(&self, left: i32) -> bool {
        let (white, blue) = self.colors_up(self.opp());
        let counter = |s: L::Slot| match self.name(s) {
            Some(names::MANA_DRAIN | names::COUNTERSPELL) => blue >= 2,
            Some(names::NO_MORE_LIES) => white >= 1 && blue >= 1 && left < 3,
            _ => false,
        };
        let mana = self.mana(self.opp());
        // Our Elite Spellbinder's exile shows the card too, castable for {2} more.
        let exiled = self.obs().cast_permissions().any(|p| {
            p.terms.player == self.opp()
                && self.obs().object(p.card.slot).zone() == Zone::Exile
                && counter(p.card.slot)
                && mana >= 2 + i32::from(p.terms.increase)
        });
        exiled || (mana >= 2 && self.hand(self.opp()).any(counter))
    }

    /// Whether we have seen a Mana Tithe in the opponent's hand, as Elite Spellbinder shows.
    pub(super) fn tithe_known(&self) -> bool {
        self.hand(self.opp()).any(|s| self.is(s, names::MANA_TITHE))
    }

    /// What removing the permanent in `slot` would give back to the other side: the
    /// permanent an Aang's Iceberg exiled "until this enchantment leaves the battlefield".
    pub(super) fn released(&self, slot: L::Slot) -> i32 {
        if !self.is(slot, names::AANGS_ICEBERG) {
            return 0;
        }
        let obs = self.obs();
        // The other side is every opponent of the Iceberg's controller.
        (obs.shown()
            .opponents_of(obs.controller(slot))
            .in_seat_order())
        .map(|o| {
            let released = obs
                .zone(ZoneKey::Of(o, Zone::Exile))
                .filter(|s| obs.memos(s).exiled_until() == Some(slot));
            obs.shown().unstacked(released).sum(|s| self.value(s))
        })
        .sum()
    }

    /// A card to take from a look at the opponent's hand, as Elite Spellbinder's: by its
    /// value, but a Mana Crypt is little to a player with lands enough, and a wheel is their
    /// way out of an emptying library. From a look at our own library, as Thundertrap
    /// Trainer's, or for the top of a scry, dying: the removal we can cast now.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn take_from_hand(&self, d: &Decision<L>) -> Option<Choice> {
        let (player, zone) = match d.prompt.purpose {
            // The cards looked at lie in a library or a hand: ours when they are in one of
            // our zones, as a card in a shared library is, else theirs.
            Purpose::Look => {
                let slot = d.about.min(|slot| slot)?;
                (self.whose(slot), self.obs().object(slot).zone())
            }
            // A scry's cards are ours, and a fateseal's are the opponent's.
            Purpose::Scry | Purpose::Surveil => {
                let slot = (0..d.len()).find_map(|i| d.candidates.object(Choice::at(i)))?;
                (self.whose(slot), Zone::Library)
            }
            _ => return None,
        };
        // Our library: dying, the answer we can cast now.
        if zone == Zone::Library && player == self.me() && self.dying() {
            let mana = self.mana(self.me());
            return Some(best(d, |c| {
                let slot = c.object()?;
                let card = self.obs().card(slot)?;
                let now = i32::from(self.p.t.def(card).front().cost.mana_value()) <= mana;
                let answer = self.name(slot).is_some_and(|n| REMOVAL.contains(&n));
                Some(self.value(slot) + 1000 * i32::from(now && answer))
            }));
        }
        if zone != Zone::Hand || player != self.opp() {
            return None;
        }
        let library = self.obs().library(self.opp()).len();
        Some(best(d, |c| {
            let slot = c.object()?;
            Some(match self.name(slot) {
                Some(names::MANA_CRYPT) if self.lands(self.opp()) >= 5 => 10,
                Some(names::TIMETWISTER | names::TIME_SPIRAL) if library <= 10 => 100,
                _ => self.value(slot),
            })
        }))
    }

    /// How many of our lands, tapped or not, make white, and how many blue (a dual land
    /// counts for both).
    pub(super) fn sources(&self) -> (i32, i32) {
        let (mut white, mut blue) = (0i32, 0i32);
        for s in self.permanents(self.me()) {
            let (w, u) = self.makes(s);
            let tokens = i32::try_from(self.obs().shown().multiplicity(s)).unwrap_or(i32::MAX);
            white = white.saturating_add(tokens.saturating_mul(i32::from(w)));
            blue = blue.saturating_add(tokens.saturating_mul(i32::from(u)));
        }
        (white, blue)
    }

    /// Whether our lands have the colors the card in `slot` costs.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn colors_for(&self, slot: L::Slot) -> bool {
        let Some(card) = self.obs().card(slot) else {
            return false;
        };
        let (white, blue) = self.sources();
        let cost = self.p.t.def(card).front().cost;
        i32::from(cost.symbols[0]) <= white && i32::from(cost.symbols[1]) <= blue
    }

    /// What a player's permanents other than lands are worth.
    pub(super) fn board(&self, who: Seat) -> i32 {
        let total: i64 = self
            .permanents(who)
            .filter(|&s| !self.has_type(s, Types::LAND))
            .map(|s| {
                let mult = i64::try_from(self.obs().shown().multiplicity(s)).unwrap_or(i64::MAX);
                i64::from(self.value(s)).saturating_mul(mult)
            })
            .fold(0i64, i64::saturating_add);
        total.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
    }

    /// Whether a card named `name` is in our hand.
    pub(super) fn holds(&self, name: &str) -> bool {
        self.hand(self.me()).any(|s| self.is(s, name))
    }

    /// The mana each counterspell in hand worth holding up costs: one our untapped sources
    /// have the colors for (they stay as they are through the opponent's turn), and Mana
    /// Tithe, which a player with a mana to spare pays, only when it is the only one.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn least_counter_mana(&self, available: i32) -> Option<i32> {
        let (white, blue) = self.colors_up(self.me());
        let castable = move |s: L::Slot| {
            self.obs().card(s).is_some_and(|c| {
                let cost = self.p.t.def(c).front().cost;
                i32::from(cost.symbols[0]) <= white && i32::from(cost.symbols[1]) <= blue
            })
        };
        let counters = self
            .hand(self.me())
            .filter(|slot| self.counter_cost(slot).is_some());
        let others = counters.any(|slot| castable(slot) && !self.is(slot, names::MANA_TITHE));
        counters
            .filter(|slot| castable(slot) && (!others || !self.is(slot, names::MANA_TITHE)))
            .min(|slot| self.counter_cost(slot).expect("a counterspell"))
            .filter(|&cost| cost <= available)
    }

    /// The mana a counterspell in hand costs; `None` for any other card.
    pub(super) fn counter_cost(&self, slot: L::Slot) -> Option<i32> {
        match self.name(slot)? {
            names::MANA_TITHE => Some(1),
            names::MANA_DRAIN | names::NO_MORE_LIES | names::COUNTERSPELL | names::REPRIEVE => {
                Some(2)
            }
            _ => None,
        }
    }

    /// Whether the opponent's Teferi keeps us to sorcery speed (Teferi, Time Raveler: "Each
    /// opponent can cast spells only any time they could cast a sorcery").
    pub(super) fn sorcery_only(&self) -> bool {
        self.permanents(self.opp())
            .any(|s| self.is(s, names::TEFERI_TIME_RAVELER))
    }
}
