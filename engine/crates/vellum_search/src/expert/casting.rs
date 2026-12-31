//! Whether a spell is worth casting now: card knowledge, the mana it leaves, counters held
//! back, life payments, wheels and steals.

use super::{COUNTER_SPARE, CRYPT_LANDS, Expert, MAJOR};
use crate::bounded::Quantity as _;
use crate::rollout::best;
use vellum_card_names::names;
use vellum_engine::card::{CastingOption, Castings, Face, FaceIx, ManaColor, Types};
use vellum_engine::{Choice, Decision, Layout, Opt, Seat, TurnStep, Zone, ZoneKey};

impl<L: Layout> Expert<'_, L> {
    /// The score of casting one of the cards with rules of their own in our main phase, or
    /// `None` for any other.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn card_cast(&self, slot: L::Slot, name: &str, costs: Castings) -> Option<i32> {
        let sorcery_only = self.sorcery_only();
        Some(match name {
            // Its coin flips, 3 damage on half our upkeeps, cost more life over these long
            // games than its mana is worth, but while we are short of lands for the spells in
            // hand.
            names::MANA_CRYPT => {
                let lands = self.lands(self.me()) as i32;
                let stuck = self.hand(self.me()).any(|s| {
                    s != slot
                        && !self.p.is_land(s)
                        && self.obs().card(s).is_some_and(|c| {
                            i32::from(self.p.t.def(c).front().cost.mana_value()) > lands + 1
                        })
                });
                if lands <= CRYPT_LANDS && stuck && self.life() > 10 {
                    990
                } else {
                    0
                }
            }
            names::TEFERI_TIME_RAVELER if self.counter_known(self.mana(self.me()) - 3) => 0,
            names::TEFERI_TIME_RAVELER => {
                // Teferi first when more is to follow: once he resolves, nothing we cast this
                // turn can be countered.
                let left = self.mana(self.me()) - 3;
                let more = self.hand(self.me()).any(|s| {
                    s != slot
                        && self.obs().card(s).is_some_and(|c| {
                            let f = self.p.t.def(c).front();
                            !f.types.intersects(Types::LAND)
                                && i32::from(f.cost.mana_value()) <= left
                        })
                });
                if more && self.opp_can_counter() {
                    1600
                } else {
                    850
                }
            }
            names::TIMETWISTER | names::TIME_SPIRAL => {
                // After any threat worth casting, and after combat: a wheel shuffles away what
                // we hold.
                if self.wheel_worth(name == names::TIME_SPIRAL)
                    && !(self.obs().turn().step() == TurnStep::PrecombatMain && self.can_attack())
                {
                    150
                } else {
                    0
                }
            }
            names::THIEVING_SKYDIVER => match self.stealable() {
                Some(worth) if !costs.is_empty() => 400 + worth,
                _ if !costs.is_empty() => 0,
                _ => self.hold_for_counter(slot, 20),
            },
            names::OVERLORD_OF_THE_MISTMOORS => {
                // In full when it can be: the impending option is the one with a cost bit. When
                // we need blockers now, impending leaves mana for another.
                let full = costs.is_empty();
                // Dying, impending's two flying Insects block now, ahead of anything else.
                // In full only when that does not tap the counter we hold up into a counter
                // they could have.
                let safe = !self.opp_can_counter() || self.keeps_counter_mana(7);
                match (full, self.dying()) {
                    (false, true) => 900,
                    (true, false) if safe => 650,
                    (true, false) => 550,
                    _ => 600,
                }
            }
            names::THE_WANDERING_EMPEROR if !sorcery_only => {
                // Flash: she waits for the opponent's turn, unless her +1 on an attacker
                // makes our attack lethal, there is a tapped creature to exile now, or the
                // opponent is tapped out.
                if self.emperor_lethal().is_some() {
                    1500
                } else if self.counter_known(self.mana(self.me()) - 4) {
                    // A counterspell we have seen waits for her.
                    0
                } else if !self.opp_can_counter() {
                    // A safe window for the best threat in hand, before any removal.
                    750
                } else if self.tapped_target(25).is_some() {
                    600
                } else {
                    0
                }
            }
            _ => return None,
        })
    }

    /// The mana we would have left after casting face `f` with the casting options `costs`.
    pub(super) fn mana_after(&self, f: &Face, costs: Castings) -> i32 {
        let mut cost = i32::from(f.cost.mana_value());
        for option in costs.paid(f, self.p.t.keyed_grants()) {
            match option {
                CastingOption::Kicker { cost: c, min_x, .. } => {
                    cost += i32::from(c.mana_value() + min_x);
                }
                CastingOption::Offspring(c)
                | CastingOption::StickerKicker(c)
                | CastingOption::Multikicker(c)
                | CastingOption::Repeated(c)
                | CastingOption::Squad(c)
                | CastingOption::Buyback(c)
                | CastingOption::BuybackParts { cost: c, .. }
                | CastingOption::Additional { cost: c, .. }
                | CastingOption::AdditionalForFlash { cost: c, .. }
                | CastingOption::Entwine { cost: c, .. } => cost += i32::from(c.mana_value()),
                CastingOption::SquadCost(c) => cost += i32::from(c.mana.mana_value()),
                CastingOption::Replicate { .. }
                | CastingOption::ReducingSacrifice { .. }
                | CastingOption::OptionalSacrificeMany { .. }
                | CastingOption::ReducingExileFromHand { .. }
                | CastingOption::ReducingExileFromGraveyard { .. }
                | CastingOption::ReducingTap { .. }
                | CastingOption::Assist
                | CastingOption::RemoveCountersForReduction { .. }
                | CastingOption::FlashUntilCleanup
                | CastingOption::FromExile
                | CastingOption::Retrace
                | CastingOption::FromGraveyard { .. }
                | CastingOption::FromGraveyardExiled { .. }
                | CastingOption::Bargain
                | CastingOption::Gift
                | CastingOption::Casualty(_)
                | CastingOption::CasualtyX { .. }
                | CastingOption::Conspire
                | CastingOption::Evidence(_)
                | CastingOption::Teamwork(_)
                | CastingOption::TeamworkFlash(_)
                | CastingOption::Aftermath => {}
                // Offering reduces the mana cost by what its caster sacrifices.
                CastingOption::Reduced { keyword, .. } if !keyword.alternative() => {}
                // An alternative cost, instead of the mana cost.
                CastingOption::Impending { cost: c, .. }
                | CastingOption::Awaken { cost: c, .. }
                | CastingOption::FromGraveyardAlt { cost: c, .. }
                | CastingOption::FromGraveyardAltExiled { cost: c, .. }
                | CastingOption::Rewritten { cost: c, .. }
                | CastingOption::Evoke { cost: c, .. }
                | CastingOption::Dash(c)
                | CastingOption::Warp { cost: c, .. }
                | CastingOption::Alternative { cost: c, .. }
                | CastingOption::AlternativeAsInstant { cost: c, .. }
                | CastingOption::AlternativeFrom { cost: c, .. }
                | CastingOption::Escape { cost: c, .. }
                | CastingOption::Flashback { cost: c, .. }
                | CastingOption::FlashbackMinX { cost: c, .. }
                | CastingOption::Mutate { cost: c, .. }
                | CastingOption::Miracle(c)
                | CastingOption::Madness(c)
                | CastingOption::MadnessPaying { cost: c, .. }
                | CastingOption::Foretell(c)
                | CastingOption::Blitz { cost: c, .. }
                | CastingOption::Reduced { cost: c, .. }
                | CastingOption::Bestow { cost: c, .. }
                | CastingOption::MoreThanMeetsTheEye(c)
                | CastingOption::Disturb(c) => cost = i32::from(c.mana_value()),
                // An action in place of any mana.
                CastingOption::KeyedParts { .. } => cost = 0,
                // Jump-start adds a discard to the mana cost; the other keyed ways replace it.
                CastingOption::Keyed { keyword, cost: c } => {
                    if keyword.alternative() {
                        cost = i32::from(c.mana_value());
                    }
                }
                CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_)
                | CastingOption::DisguiseReduced { .. } => cost = 3,
                CastingOption::Fuse | CastingOption::Prototype { .. } => (),
            }
        }
        self.mana(self.me()) - cost
    }

    /// Whether casting `card` would tap us out into a Mana Tithe we have not seen: the
    /// opponent holds a card and has white mana up, and no Mana Tithe is anywhere we can see.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn tithe_risk(&self, card: L::Card) -> bool {
        let cost = i32::from(self.p.t.def(card).front().cost.mana_value());
        let opp = self.opp();
        let white = |s: L::Slot| self.makes(s).0;
        self.mana(self.me()) - cost <= 0
            && !self.hand(opp).is_empty()
            && (!vellum_engine::Number::is_zero(self.obs().player(opp).mana()[ManaColor::White])
                || self.permanents(opp).any(|s| !self.tapped(s) && white(s)))
            && self.in_their_deck(names::MANA_TITHE)
            && !self.seen(names::MANA_TITHE)
    }

    /// Whether we can see a card named `name` outside the opponent's hand and library.
    pub(super) fn seen(&self, name: &str) -> bool {
        let obs = self.obs();
        let mut zones = obs.zone(ZoneKey::Of(self.me(), Zone::Hand));
        for p in obs.players().in_seat_order() {
            zones = zones
                | obs.zone(ZoneKey::Of(p, Zone::Graveyard))
                | obs.zone(ZoneKey::Of(p, Zone::Exile));
        }
        zones.any(|s| self.is(s, name))
            || obs.battlefield().iter().any(|&s| self.is(s, name))
            || obs
                .stack()
                .iter()
                .any(|e| self.p.t.def(e.card()).name == name)
    }

    /// `v`, or 0 when casting the card in `slot` would leave less mana than the cheapest
    /// counterspell in hand costs and the card is a minor one.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn hold_for_counter(&self, slot: L::Slot, v: i32) -> i32 {
        let Some(card) = self.obs().card(slot) else {
            return v;
        };
        let worth = i32::from(self.p.values.get(card).value);
        // Under their Teferi our counters wait for our own turn.
        if self.sorcery_only() {
            return v;
        }
        // Against a hand of three or more, any spell short of a major threat waits.
        let minor = if self.hand_size(self.opp()) >= 3 {
            MAJOR
        } else {
            COUNTER_SPARE
        };
        if worth >= minor
            || self.hand(self.opp()).is_empty()
            || self.dying()
            || !self.opp_major_next()
        {
            return v;
        }
        let Some(keep) = self.least_counter_mana(i32::MAX) else {
            return v;
        };
        let cost = i32::from(self.p.t.def(card).front().cost.mana_value());
        if self.mana(self.me()) - cost >= keep {
            v
        } else {
            0
        }
    }

    /// Whether the opponent could cast a major threat on their next turn, worth the counter
    /// held up for it: the cheapest cost three (Teferi, Adeline), with their lands, a land
    /// drop and Mana Crypt's two.
    fn opp_major_next(&self) -> bool {
        let opp = self.opp();
        let crypts = self.tokens(
            self.permanents(opp)
                .filter(|&s| self.is(s, names::MANA_CRYPT)),
        );
        (self.lands(opp).saturating_add(1)).saturating_add(crypts.saturating_mul(2)) >= 3
    }

    /// Whether spending `cost` leaves the mana for the cheapest counterspell or flash threat
    /// in hand, if any: what we hold mana up for on the opponent's turn.
    pub(super) fn keeps_counter_mana(&self, cost: i32) -> bool {
        // Only what our mana can cast is worth keeping it for. Teferi can prevent us
        // casting any spell during their turn.
        if self.sorcery_only() {
            return true;
        }
        let mana = self.mana(self.me());
        let flash_cost = |slot| match self.name(slot) {
            Some(names::THE_WANDERING_EMPEROR | names::SPHINX_OF_FALSE_CONCLUSIONS) => 4,
            Some(names::MALCOLM_ALLURING_SCOUNDREL) => 2,
            _ => i32::MAX,
        };
        let flash = self
            .hand(self.me())
            .min(flash_cost)
            .filter(|&value| value <= mana);
        self.least_counter_mana(mana)
            .into_iter()
            .chain(flash)
            .min()
            .is_none_or(|keep| mana - cost >= keep)
    }

    /// Soporific Springs: "As this land enters, you may pay 3 life. If you don't, it enters
    /// tapped." Pay only when its mana now is the one that lets a card in hand be cast, this
    /// turn or on theirs.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn pay_life(&self, d: &Decision<L>) -> Choice {
        let springs = |s: L::Slot| self.is(s, names::SINK_INTO_STUPOR);
        let untapped_springs = self.tokens(
            self.permanents(self.me())
                .filter(|&s| springs(s) && !self.tapped(s)),
        );
        let others = self.mana(self.me()) - untapped_springs as i32;
        // Its {U} with the white and blue we have up, Soporific Springs left out.
        let (white, blue) = self.colors_up(self.me());
        let up = i32::from(
            self.permanents(self.me())
                .any(|s| springs(s) && !self.tapped(s)),
        );
        let enables = self.hand(self.me()).any(|s| {
            !springs(s)
                && !self.p.is_land(s)
                && self.obs().card(s).is_some_and(|c| {
                    let cost = self.p.t.def(c).front().cost;
                    i32::from(cost.mana_value()) == others + 1
                        && i32::from(cost.symbols[0]) <= white
                        && i32::from(cost.symbols[1]) <= blue - up + 1
                })
        });
        let yes = enables && self.life() > 10;
        best(d, |c| {
            Some(i32::from((c.option() == Some(Opt::Yes)) == yes))
        })
    }

    /// Whether `draws` draws by choice now leave a card for our next draw step, the draw from
    /// an empty library losing the game
    /// ([CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b)); once the library
    /// runs low, only as the rollout policy may draw (a wheel in hand, or our Jace, Wielder
    /// of Mysteries out).
    pub(super) fn draw_safe(&self, draws: usize) -> bool {
        self.obs().library(self.me()).len() > draws && self.p.may_draw()
    }

    /// Whether our Jace, Vryn's Prodigy could loot now: "{T}: Draw a card, then discard a card."
    pub(super) fn can_loot(&self) -> bool {
        self.draw_safe(1)
            && self.creatures(self.me()).any(|s| {
                let o = self.obs().object(s);
                self.is(s, names::JACE_VRYNS_PRODIGY)
                    && o.face() == FaceIx::FRONT
                    && !o.is_tapped()
                    && !o.is_summoning_sick()
            })
    }

    /// Whether any creature of ours could attack this turn.
    pub(super) fn can_attack(&self) -> bool {
        self.creatures(self.me()).any(|s| {
            let o = self.obs().object(s);
            !o.is_tapped() && !o.is_summoning_sick() && { self.obs().derived(s).power }
                > <L::Pt as vellum_engine::Number>::ZERO
        })
    }

    /// Whether a wheel gives us more than the opponent: each player shuffles their hand away
    /// and draws seven, so we gain what the opponent's hand has over ours. Time Spiral also
    /// untaps six lands, so it is worth even cards.
    pub(super) fn wheel_worth(&self, spiral: bool) -> bool {
        // Our hand after casting it, if it is cast from there.
        let wheel = if spiral {
            names::TIME_SPIRAL
        } else {
            names::TIMETWISTER
        };
        let from_hand = self.hand(self.me()).any(|s| self.is(s, wheel));
        // Cast from the graveyard (Jace, Telepath Unbound's −3), it is not shuffled in either.
        let own = from_hand
            || self
                .obs()
                .graveyard(self.me())
                .iter()
                .any(|&s| self.is(s, wheel));
        let ours = self.hand_size(self.me()) as i32 - i32::from(from_hand);
        let theirs = self.hand_size(self.opp()) as i32;
        let gain = theirs - ours;
        // Never refill the opponent's hand when the board is already winning.
        let power: i64 = self
            .creatures(self.me())
            .map(|s| {
                let p = self.obs().derived(s).power.quantity_i64().max(0);
                let mult = i64::try_from(self.obs().shown().multiplicity(s)).unwrap_or(i64::MAX);
                p.saturating_mul(mult)
            })
            .fold(0i64, i64::saturating_add);
        let winning = power >= self.obs().player(self.opp()).life().quantity_i64();
        // Nor when far behind, facing a swing for half our life or low on it: a wheel refills
        // the hand that wins the game for them.
        let behind = 2i64.saturating_mul(self.threat_past(None)) >= self.life()
            || self.life() <= 7
            || (i64::from(self.board(self.opp())) - i64::from(self.board(self.me())) >= 100
                && self.life() < self.obs().player(self.opp()).life().quantity_i64());
        // Out of cards, it refuels us at least as much as them.
        let refill = gain >= 2 || (gain >= 0 && ours <= 1);
        // A wheel shuffles our graveyard back in: the way out of drawing from an empty library.
        let me = self.me();
        // The cards it shuffles into our library, to draw seven from.
        let pool = self.obs().library(me).len()
            + self.obs().graveyard(me).len()
            + self.hand_size(me) as usize
            - usize::from(own);
        let decking = self.obs().library(me).len() <= 1 && pool >= 8;
        // Nor while we hold a real spell the wheel would shuffle away, one our lands have the
        // colors for.
        let holding = self.hand(self.me()).any(|s| {
            !self.is(s, wheel)
                && !self.p.is_land(s)
                && self.value(s) >= COUNTER_SPARE
                && self.colors_for(s)
        });
        // Our hand empty and theirs full, it refuels us more than them, behind or not; so
        // does one that gives them two cards or fewer and us three more than them.
        let empty = (ours == 0 && theirs >= 3) || (theirs >= 5 && gain >= 3);
        // Never with fewer than seven cards to draw, nor by choice with too few to leave one for
        // our next draw step
        // ([CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b): "If a player
        // attempted to draw a card from a library with no cards in it ... that player loses
        // the game").
        let (survives, drawable) = (pool >= 7, pool >= 8);
        // When their next attack kills us through our blockers, it is the way out, while it
        // leaves mana to cast what it draws: Time Spiral untaps six lands, Timetwister costs
        // three.
        let left = if spiral {
            self.mana(me) - 6 + self.lands(me).min(6) as i32
        } else {
            self.mana(me) - 3
        };
        let out = self.threat_past(None) >= self.life() && left >= 3;
        survives
            && (decking
                || out
                || (drawable && !winning && !holding && (empty || (!behind && refill))))
    }

    /// The value of the best artifact of the opponent's that Thieving Skydiver could take,
    /// if one is worth taking.
    fn stealable(&self) -> Option<i32> {
        self.artifacts(self.opp())
            .map(|s| self.value(s))
            .filter(|&v| v >= 30)
            .max()
    }

    /// A player's artifacts by their cards, Mana Crypt, Staff and Maps: not a creature that
    /// Swift Reconfiguration made a Vehicle, which no one could crew.
    #[allow(
        clippy::disallowed_methods,
        reason = "the expert's card knowledge reads the printed face of a card it plans with, or of a stack entry"
    )]
    pub(super) fn artifacts(&self, controller: Seat) -> impl Iterator<Item = L::Slot> + '_ {
        self.permanents(controller).filter(|&s| {
            self.obs().card(s).is_some_and(|c| {
                let face = self.obs().object(s).face();
                self.p.t.def(c).face(face).types.intersects(Types::ARTIFACT)
            })
        })
    }

    /// The most valuable tapped creature of the opponent's worth at least `min`.
    pub(super) fn tapped_target(&self, min: i32) -> Option<L::Slot> {
        self.creatures(self.opp())
            .filter(|&s| self.tapped(s))
            .filter(|&s| self.value(s) >= min)
            .max_by_key(|&s| self.value(s))
    }
}
