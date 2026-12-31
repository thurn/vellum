//! Evaluating the amount a card's effect asks for in the current scene, under the rules the
//! parent declares, and a player's devotion.
//!
//! Implements: CR 700.5

use super::rounding;
use vellum_card::mana::devotion_symbols;
use vellum_card::{Amount, Colors, CostAction, Filter, Objects, PaidAmount, Players};
use vellum_kernel::Number;
use vellum_kernel::mana_memory::marks::ManaMark;

use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;

use super::Scene;
use crate::bitboard::Bitboard;

mod aggregate;
mod departed;
mod divided;
mod piles;
mod players;
mod stationed;
mod stickers;
mod symbols;
mod tally;

use tally::dungeons_named;

impl<L: Layout> Scene<'_, L> {
    /// Whether at least the colored and total mana in `cost` was spent to cast this spell or
    /// the spell that became this permanent ([`vellum_card::Condition::SpentMana`]). Checked at
    /// trigger time and on resolution (see CR 603.4); if the permanent left the battlefield
    /// after triggering (such as an evoked creature sacrificed first), what was spent never
    /// changes.
    #[cold]
    #[inline(never)]
    pub(super) fn spent_mana(&self, cost: vellum_card::ManaCost) -> bool {
        let Some(r) = self.subject.of.source else {
            return false;
        };
        if !self.s.is_current(r) {
            return self.costs.is_none();
        }
        let total = self.s.mana_spent(r.slot);
        if u64::from(total) < cost.total(0) {
            return false;
        }
        for &color in &vellum_card::ManaColor::ALL {
            let need = u32::from(cost.symbols[color.index()]);
            if need > 0 && self.s.color_spent(r.slot, color) < need {
                return false;
            }
        }
        if !cost.hybrid.is_empty() {
            let spent = vellum_card::ManaColor::ALL.map(|color| self.s.color_spent(r.slot, color));
            return crate::casting::spent_pays(cost, spent);
        }
        true
    }

    /// The value of X: the one a player chose as this resolution had them pay a cost with {X} in
    /// it (see CR 107.3f), else the one announced.
    #[inline]
    pub(in crate::interpret) fn x_value(&self) -> L::Count {
        self.registers.paid_x.unwrap_or(self.x)
    }

    /// The value of `amount` before it is used, which may be below zero.
    pub(crate) fn value(&self, amount: Amount) -> Result<i64, Full> {
        Ok(match amount {
            Amount::Fixed(n) => i64::from(n),
            // A spell keeps the total of what its cost took as its X (`casting::parts::paid`).
            Amount::Paid(PaidAmount::TotalPowerPaid) => vellum_kernel::Number::to_i64(self.x),
            Amount::ManaValue(Objects::Paid(CostAction::Discard))
                if self.paid_object().is_none() =>
            {
                self.x.to_i64()
            }
            Amount::X => vellum_kernel::Number::to_i64(self.x_value()),
            Amount::TwoToTheX => {
                rounding::two_to_the(vellum_kernel::UnsignedNumber::to_u64(self.x_value()))
            }
            // See CR 608.2d, see CR 614.12a: this resolution's chosen number, else the source's.
            Amount::ChosenNumber => {
                let kept = self.registers.number;
                let chosen = match self.registers.chosen {
                    _ if kept.is_some() => kept,
                    Some(vellum_kernel::chosen::ChosenValue::Number(n)) => Some(n),
                    _ => (self.subject.of.source).and_then(|source| {
                        match self
                            .s
                            .chosen_by(source, vellum_card::ChosenKind::ANY_NUMBER)
                        {
                            Some(vellum_kernel::chosen::ChosenValue::Number(n)) => Some(n),
                            _ => None,
                        }
                    }),
                };
                i64::from(chosen.unwrap_or(0))
            }
            Amount::ThatMany => self.registers.outcome.number.to_i64(),
            Amount::Paid(PaidAmount::CountersPaid) => self.registers.counters_paid.to_i64(),
            Amount::DestroyedThisWay => self.registers.destroyed_count,
            Amount::CountersPutThisWay => self.registers.counters_put_this_way,
            Amount::DestroyedMatching(_)
            | Amount::SacrificedMatching(_)
            | Amount::PowerExiledMatching(_)
            | Amount::ManaValueDestroyed => self.left_matching(amount),
            Amount::AttachedToRecipient(filter) => self.attached_to_recipient(*filter),
            Amount::NontokensExiledThisWay => self.registers.outcome.exiled_nontokens.to_i64(),
            Amount::KeptOnTop => self.registers.kept_on_top.to_i64(),
            Amount::DistinctDieResults => self.registers.die_group.distinct.into(),
            Amount::ChosenBefore => self.registers.chosen_before.to_i64(),
            Amount::Votes(option) => i64::from(self.registers.votes[usize::from(option)]),
            Amount::VotesReceived => self.votes_received(),
            Amount::Carried if let Some(n) = self.registers.saved_count => n,
            // CR 608.2h: settled once, as the effect that made the delayed ability was
            // applied.
            // What a delayed trigger carries, or what a "when you cast" ability kept as it
            // triggered (`trigger::fires`), which the card table allows in no other ability.
            Amount::Carried
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::ModesChosen
            | Amount::Paid(
                PaidAmount::TimesReplicated
                | PaidAmount::CrewPaymentCount
                | PaidAmount::ManaSpentOnEntrants
                | PaidAmount::UpkeepManaSpent(_),
            )
            | Amount::PlayersAttacked
            | Amount::WereAttached(_)
            | Amount::WerePermanents(_)
            | Amount::GreatestMovedManaValue => self.subject.info.amount.to_i64(),
            // The die this resolution rolled, or else the one the ability triggered on.
            Amount::DieResult => {
                (self.registers.die_result).unwrap_or_else(|| self.triggered_die_result())
            }
            Amount::GreatestDamageThisTurn => self.s.greatest_damage(self.t).to_i64(),
            // The times the source, a spell or the permanent it became, was kicked
            // (see CR 702.33d; see CR 702.157a), which the ability of one that has left kept.
            Amount::Paid(PaidAmount::TimesPaid(index)) => {
                (self.source()).map_or(0, |spell| self.s.times_paid(spell.slot, index).to_i64())
            }
            Amount::Paid(PaidAmount::TimesKicked) => match self.source() {
                Some(spell) => self.kicks(self.s.times_kicked(spell.slot)),
                None => self.departed_kicks(),
            },
            // What the source remembers of the creature its emerge cost sacrificed (see
            // CR 702.119a), which its enters ability kept as it triggered (`trigger::entered`).
            Amount::Paid(PaidAmount::EmergeToughness) => match self.source() {
                Some(this) => self.s.emerge_toughness(this.slot).to_i64(),
                None => self.subject.info.amount.to_i64(),
            },
            Amount::Paid(PaidAmount::SacrificedForSpell) | Amount::NotedOnSpell(_) => {
                (self.source()).map_or(0, |s| self.s.number_for_spell(s.slot).to_i64())
            }
            // See CR 608.2i: a creature that crewed the Vehicle counts wherever it is now, and a
            // Vehicle that has left is read from its last-known row
            // (`look_back::keep_marked_sources`).
            Amount::Paid(PaidAmount::CrewersThisTurn) => match self.source() {
                Some(vehicle) => i64::from(self.s.crewers(vehicle.slot)),
                None => self.departed_this(|row| i64::from(row.helped.crewers())),
            },
            // See CR 608.2h: a source that has left is read from its last-known row
            // (`look_back::keep_source_stats`). The card table refuses it of anything else.
            Amount::DamageTakenThisTurn(objects) => match self.objects(*objects).sole() {
                Some(slot) => self.s.damage_taken(slot).to_i64(),
                None if matches!(objects, Objects::Target(_)) => 0,
                None => self.departed_this(|row| row.damage_taken.to_i64()),
            },
            // Noted of the permanent as it was, so it answers for one that has left too.
            Amount::TimesRegeneratedThisTurn(_) => (self.subject.of.source)
                .map_or(0, |permanent| self.s.times_regenerated(permanent).to_i64()),
            Amount::BushidoPoints(_) => unreachable!("only a static ability adds up bushido"),
            // The card table leaves it to the layers, which read each permanent's own.
            Amount::AttacksThisTurn(_) => {
                unreachable!("only a static ability counts a permanent's attacks")
            }
            Amount::GreatestExiledThisTurn(_) => {
                unreachable!("only a static ability reads what its permanent noted")
            }
            Amount::LargestStoredResultGroup(_) => {
                unreachable!("only a static ability reads the results stored on its permanent")
            }
            // Remembered by the spell as it became cast (`casting::steps::counts`).
            Amount::AsCast(amount) => self.amount_as_cast(amount),
            Amount::DamageDealtByThisToPlayerThisTurn(players) => self.dealt_by_this(players),
            Amount::DamageBySourceThisTurn(_) => self.dealt_by_this_in_all(),
            Amount::DamageTakenFromThisTurn { victim, by } => self.damage_taken_from(victim, by),
            Amount::DamageTakenThisTurnFrom(victim, sources) => {
                self.damage_from_others(victim, sources)
            }
            // The colors of mana spent to cast this spell, which it remembers on the stack
            // while it resolves; a copy remembers none, and an ability is no spell.
            // A permanent's enters trigger kept the number as it triggered (`trigger::entered`).
            Amount::Paid(PaidAmount::ColorsSpent) => match self.source() {
                Some(this) => self.s.colors_spent_on(this.slot).count_ones().into(),
                None if crate::stack::trigger::ability(self.t, &self.subject.of)
                    .counts_colors_as_it_enters() =>
                {
                    self.subject.info.amount.to_i64()
                }
                None => 0,
            },
            Amount::Paid(PaidAmount::ColorsSpentOf(objects)) => self.colors_spent_of(objects),
            // The colors the ability's entry keeps where it would keep its X, a bit each
            // (`StackEntry::activation_spent`).
            Amount::Paid(PaidAmount::ActivationColorsSpent) => self.x.to_i64().count_ones().into(),
            // See CR 608.2h: a source that has left is read from its last-known row
            // (`look_back::keep_source_stats`). The card table refuses it of anything else.
            Amount::TimesMutated(objects) => match self.objects(objects).sole() {
                Some(slot) => self.s.times_mutated(slot).to_i64(),
                None => self.departed_this(|row| {
                    i64::try_from(row.helped.times_mutated()).unwrap_or(i64::MAX)
                }),
            },
            // Divided amounts are read directly by the damage and counter interpreters.
            Amount::Divided { .. } => 0,
            Amount::DividedEvenly { spec, total } => self.divided_evenly(spec, total)?,
            // The total amount of mana spent to cast each spell (or the spell that became
            // each permanent); 0 for copies or spells cast without spending mana.
            Amount::Devoured(_) => self.devoured(State::devoured_of),
            Amount::DevouredMatching(..) => self.devoured(State::devoured_matching_of),
            // See CR 608.2h: "if it’s no longer in that zone ... the effect uses the
            // object’s last known information." What was spent on a spell countered before
            // Prompto Argentum's trigger resolves is read from the row kept as it left.
            Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn))
                if self.triggered_on().is_none() =>
            {
                self.departed_triggered_on_mana_spent()
            }
            Amount::Paid(PaidAmount::TimesKickedOf(_)) => self.triggering_spells_kicks(),
            Amount::TriggeringX => self.triggering_spells_x(),
            Amount::Paid(PaidAmount::LifePaidToActivate(objects)) => {
                self.life_paid_to_activate(objects)
            }
            Amount::TriggeringTargets => self.triggering_spells_targets(),
            Amount::PermanentAndSpellColorsThisTurn => self.permanent_and_spell_colors(),
            Amount::Paid(PaidAmount::ManaSpent(objects)) => self.total(
                objects,
                |scene, slot| i64::from(scene.s.mana_spent(slot)),
                |known| i64::from(known.mana_spent),
            ),
            Amount::Paid(PaidAmount::ManaSpentFrom { objects, from }) => {
                self.mana_spent_from(objects, ManaMark::Subtype(from))
            }
            Amount::Paid(PaidAmount::ManaSpentFromType { objects, from }) => {
                self.mana_spent_from(objects, ManaMark::Types(from))
            }
            Amount::Paid(PaidAmount::SnowManaSpent) => {
                self.mana_spent_from(Objects::This, ManaMark::Snow)
            }
            Amount::Paid(PaidAmount::ColorSpent(_, color)) => match self.source() {
                Some(this) => self.s.color_spent(this.slot, color).into(), // Always "this".
                None => self.subject.info.amount.to_i64(),
            },
            // Kept for the spell as its cost was paid; a copy keeps none.
            Amount::Paid(PaidAmount::ColorSpentOnX(_)) => {
                (self.source()).map_or(0, |s| self.s.number_for_spell(s.slot).to_i64())
            }
            // Of those acted on, the ones each player controlled as it set out (CR 608.2h).
            Amount::ThoseOf(players) => self.those_of(players),
            Amount::ShuffledFor(players) => self.registers.shuffled_for(self.players(players)),
            Amount::DiscardedThisWayBy(players) => {
                self.registers.discard_count(self.players(players))
            }
            Amount::LifePaidThisWayBy(players) => self.registers.life_paid(self.players(players)),
            Amount::ManaPaidThisWayBy(players) => self.registers.mana_paid(self.players(players)),
            // An ability keeps how many permanents its cost took as its X (`casting::parts`).
            // One that counts the mana from a subtype spent on it keeps the number there too
            // (`State::count_activation_spent`).
            Amount::Count(Objects::Paid(_)) | Amount::Paid(PaidAmount::ActivationManaFrom(_)) => {
                self.x.to_i64()
            }
            Amount::Count(Objects::Convoked) => self.convokers(),
            Amount::Count(Objects::Sacrificed) => {
                self.registers.sacrificed.as_ref().map_or(0, |kept| {
                    i64::try_from(kept.count).expect("count_objects caps at i64::MAX")
                })
            }
            Amount::Count(objects) => self.count_named(objects),
            Amount::Times(n, amount) => self
                .value(*amount)?
                .checked_mul(n.into())
                .ok_or(Full::here())?,
            Amount::Plus(n, amount) => self
                .value(*amount)?
                .checked_add(n.into())
                .ok_or(Full::here())?,
            Amount::Sum(a, b) => self
                .value(*a)?
                .checked_add(self.value(*b)?)
                .ok_or(Full::here())?,
            // "Divided evenly, rounded down" (see CR 107.1a), and nothing to each of none.
            Amount::Quotient(of, by) => {
                let (of, by) = (self.value(*of)?, self.value(*by)?);
                of.max(0).checked_div(by).unwrap_or(0)
            }
            // See CR 107.1b: a negative result is 0.
            Amount::Difference(from, less) => {
                (self.value(*from)?.saturating_sub(self.value(*less)?)).max(0)
            }
            // See CR 107.1b: a comparison uses a negative power as it is.
            Amount::AbsoluteDifference(a, b) => (self.value(*a)?.checked_sub(self.value(*b)?))
                .and_then(i64::checked_abs)
                .ok_or(Full::here())?,
            // [CR 107.1a](https://yawgatog.com/resources/magic-rules/#R1071a): "If a spell
            // or ability could generate a fractional number, the spell or ability will tell
            // you whether to round up or down."
            Amount::DividedBy { of, by } => self.value(*of)?.max(0) / i64::from(by),
            Amount::AtMost(most, amount) => self.value(*amount)?.min(i64::from(most)),
            Amount::Half { of, round_up } => rounding::round_half(self.value(*of)?, round_up),
            Amount::Fraction {
                of,
                divisor,
                round_up,
            } => {
                let whole = self.value(*of)?.max(0).unsigned_abs();
                i64::try_from(vellum_card::fraction(whole, divisor, round_up)).unwrap_or(i64::MAX)
            }
            Amount::Greatest(stat, objects) => self.greatest(stat, *objects),
            Amount::Least(stat, objects) => self.least(stat, *objects),
            Amount::Distinct(quality, objects) => self.distinct(quality, *objects),
            Amount::AllPlayerCounters(players) => self.all_player_counters(players),
            Amount::MatchingManaValues(objects) => {
                let n = super::distinct::sharing_a_value::<L, _>(self.objects(*objects), |slot| {
                    self.s.mana_value(self.t, slot)
                });
                i64::try_from(n).unwrap_or(i64::MAX)
            }
            Amount::UnlockedDoors(objects) => {
                let doors = self.s.unlocked_doors(self.t, self.objects(*objects));
                i64::try_from(doors).unwrap_or(i64::MAX)
            }
            Amount::Party(players) => (self.players(players).in_seat_order())
                .map(|player| i64::from(self.s.party_size(self.t, player)))
                .sum(),
            Amount::PlayerCounters(players, kind) => self.player_counter_total(players, kind),
            // See CR 608.2h: "the effect uses the object's last known information."
            Amount::NotedLifeTotal(Objects::This) if self.source().is_none() => self
                .s
                .carried_life(self.subject.info)
                .map_or(0, Number::to_i64),
            Amount::NotedLifeTotal(objects) => self.total(
                objects,
                |scene, slot| scene.s.noted_life(slot).map_or(0, Number::to_i64),
                |_| 0,
            ),
            // An ability whose source has left kept the number as it left (see CR 608.2h).
            Amount::Paid(PaidAmount::EntryLifePaid(_)) => match self.source() {
                Some(source) => (self.s.entry_life_paid(source.slot)).map_or(0, Number::to_i64),
                None => (self.s.carried_life(self.subject.info))
                    .map_or_else(|| self.x.to_i64(), Number::to_i64),
            },
            // See CR 119.1: a player's life total, which may be below zero.
            Amount::Life(players) => {
                let life = |p| self.s.player(p).life().to_i64();
                self.players(players).in_seat_order().map(life).sum()
            }
            // See CR 106.4: "it can stay in the player's mana pool as unspent mana."
            Amount::UnspentMana(players) => self.unspent_mana(players, None),
            Amount::UnspentManaOf(players, color) => self.unspent_mana(players, Some(color)),
            Amount::ExcessDamage(objects) => self.excess_damage(objects),
            Amount::AbilitiesAmong(listed, objects) => self.abilities_among(listed, *objects),
            Amount::GreatestSharingCreatureType(objects) => {
                self.greatest_sharing_creature_type(*objects)
            }
            // A player who has left the game is not counted (see CR 102.1): "A player is one of
            // the people in the game."
            Amount::PlayerCount(players) => {
                i64::try_from(self.players(players).in_seat_order().count())
                    .map_err(|_| Full::here())?
            }
            Amount::Speed(players) => self.marked(players, State::speed),
            Amount::CompletedDungeonsDistinct(players) => self.marked(players, dungeons_named),
            Amount::PlayersLost => i64::try_from(self.s.players_lost_count()).unwrap_or(i64::MAX),
            Amount::RemovedFromDraft(card) => self.t.draft_notes(self.you(), card).removed.into(),
            Amount::HighestNotedInDraft(card) => {
                self.t.draft_notes(self.you(), card).highest.into()
            }
            Amount::CommanderCasts(players) => self.commander_casts(players),
            Amount::CastsOfCommander(objects) => self.casts_of_commander(objects),
            Amount::GreatestCommanderManaValue(players) => {
                self.greatest_commander_mana_value(players)
            }
            Amount::IdentityColors(players) => self.identity_colors(players),
            // Recorded as the turn began, and kept for a player who has left since (see
            // CR 608.2h), so these read every player named.
            Amount::LifeAsTurnBegan(players) => (self.players(players).in_seat_order())
                .map(|player| self.s.life_as_turn_began(player).to_i64())
                .sum(),
            Amount::UntappedLandsAsTurnBegan(players) => {
                self.marked(players, State::untapped_lands_as_turn_began)
            }
            Amount::LandsPlayedThisTurn(players) => {
                self.marked(players, |s, player| s.player(player).lands_played())
            }
            // The format gives each player theirs (see CR 103.4).
            Amount::StartingLife(players) => self
                .players(players)
                .in_seat_order()
                .map(|player| i64::from(self.t.format().starting_life(player)))
                .sum(),
            // See CR 700.11 and see CR 700.13: each player's tally of the span, summed
            // (`scene::amounts::tally`).
            Amount::Tally(players, tally, span) => self.tally(players, tally, span),
            Amount::Most(players, amount) => self.extreme(players, *amount, i64::max)?,
            // The mirror of `Amount::Most`: the fewest any of the players has.
            Amount::Fewest(players, amount) => self.extreme(players, *amount, i64::min)?,
            // Each is read in your place; yours is read as it stands.
            Amount::PlayersWithMore(players, amount) => {
                self.players_with_more(players, 1, *amount)?
            }
            Amount::PlayersWithAtLeastMore(players, by, amount) => {
                self.players_with_more(players, by, *amount)?
            }
            // The players the condition holds for, each read as "you", as `Amount::Most` reads
            // its amount.
            Amount::PlayersWho(players, condition) => {
                let mut n = 0;
                for player in self.counted_players(players, &amount).in_seat_order() {
                    if self.as_player(player, |theirs| theirs.try_holds(condition))? {
                        n += 1;
                    }
                }
                n
            }
            Amount::Devotion { players, colors } => self.devotion(players, colors),
            Amount::ManaSymbols { objects, colors } => self.mana_symbols(objects, colors),
            Amount::If { .. } => self.value_if(amount)?,
            // See CR 603.10a: a "put into a graveyard from the battlefield" trigger looks back.
            Amount::Power(Objects::TriggeredOn)
            | Amount::Toughness(Objects::TriggeredOn)
            | Amount::BasePower(Objects::TriggeredOn)
            | Amount::ManaValue(Objects::TriggeredOn)
            | Amount::ColorsOf(Objects::TriggeredOn)
            | Amount::Counters(Objects::TriggeredOn, _)
            | Amount::AllCounters(Objects::TriggeredOn)
                if self
                    .of_what_left_for_the_graveyard(Objects::TriggeredOn)
                    .is_some() =>
            {
                self.left_for_the_graveyard_number(amount)
            }
            // See CR 608.2h: "if it’s no longer in that zone ... the effect uses the object’s
            // last known information." The object an ability triggered on or carries that
            // has left, as evolve's entering creature, is read from the row kept as it left.
            Amount::Power(that) if self.reads_departed(that) => {
                self.departed_triggered_on(|row| row.derived.power.to_i64())
            }
            Amount::Toughness(that) if self.reads_departed(that) => {
                self.departed_triggered_on(|row| row.derived.toughness.to_i64())
            }
            // What the source was attached to, as "enchanted creature deals damage equal to its
            // power" reads of a creature that has left (see CR 608.2h).
            Amount::Power(Objects::AttachedTo) if self.objects(Objects::AttachedTo).is_empty() => {
                (self.departed_host()).map_or(0, |row| row.derived.power.to_i64())
            }
            Amount::Toughness(Objects::AttachedTo)
                if self.objects(Objects::AttachedTo).is_empty() =>
            {
                (self.departed_host()).map_or(0, |row| row.derived.toughness.to_i64())
            }
            // What an earlier instruction sacrificed, as it last was (see CR 608.2h).
            Amount::Power(Objects::Sacrificed)
            | Amount::Toughness(Objects::Sacrificed)
            | Amount::ManaValue(Objects::Sacrificed)
            | Amount::ColorsOf(Objects::Sacrificed)
            | Amount::Counters(Objects::Sacrificed, _)
            | Amount::AllCounters(Objects::Sacrificed) => self.sacrificed_number(amount),
            // "The toughness of the creature you sacrificed this way": those of the sacrificed
            // permanents the filter matched, as each last was (see CR 608.2h).
            Amount::Toughness(Objects::Matching(Objects::Sacrificed, filter)) => {
                self.toughness_sacrificed_matching(filter)
            }
            // See CR 702.184c: a creature may station with its toughness instead.
            Amount::Power(Objects::Paid(CostAction::Tap)) if self.stations_otherwise() => {
                self.stationed()
            }
            // See CR 608.2h: "if it’s no longer in that zone ... the effect uses the object’s
            // last known information." What a cost took and has since left, as a sacrificed
            // creature, is read from the row kept as it left.
            Amount::Power(Objects::Paid(_)) if self.paid_gone() => {
                self.departed_paid(|row| row.derived.power.to_i64())
            }
            Amount::Toughness(Objects::Paid(_)) if self.paid_gone() => {
                self.departed_paid(|row| row.derived.toughness.to_i64())
            }
            Amount::ManaValue(Objects::Paid(_)) if self.paid_gone() => {
                self.departed_paid_mana_value()
            }
            Amount::ColorsOf(Objects::Paid(_)) if self.paid_gone() => {
                self.departed_paid(|row| color_count(row.derived.colors))
            }
            // See CR 608.2h: "if it’s no longer in that zone ... the effect uses the
            // object’s last known information." When an ability's source has left its zone
            // (such as a dies trigger reading the creature's power), read its last-known row.
            Amount::Power(Objects::This) if self.objects(Objects::This).is_empty() => {
                self.departed_this(|row| row.derived.power.to_i64())
            }
            Amount::Toughness(Objects::This) if self.objects(Objects::This).is_empty() => {
                self.departed_this(|row| row.derived.toughness.to_i64())
            }
            Amount::Power(Objects::MovedForPlayer(players)) => self.power_moved_for(*players),
            Amount::Power(objects) => self.total_power(objects),
            Amount::BasePower(objects) => self.base_power_of(objects),
            // Read for one permanent at a time (`Run::amount_of_each`).
            Amount::OfEach(amount) => self.value(*amount)?,
            Amount::Toughness(objects) => self.total(
                objects,
                |scene, slot| scene.s.toughness(scene.t, slot).to_i64(),
                |known| known.toughness.to_i64(),
            ),
            // See CR 608.2h: "if it’s no longer in that zone ... the effect uses the
            // object’s last known information." The original spell's chosen face and X
            // survive when an ability still needs them after it has left the stack. A permanent
            // or a card that its ability's cost moved is read from the row kept as it left.
            Amount::ManaValue(Objects::This) if self.objects(Objects::This).is_empty() => {
                self.departed_this_mana_value()
            }
            // See CR 608.2h: "if it’s no longer in that zone ... the effect uses the object’s
            // last known information." A spell a cast trigger triggered on that has left the
            // stack, as one countered before Ancient Cornucopia's trigger resolves, is read
            // from the row the kernel kept as it left; a permanent from its last-known row.
            Amount::ColorsOf(Objects::TriggeredOn) if self.triggered_on().is_none() => {
                color_count(self.departed_triggered_on_colors())
            }
            Amount::ChosenColorsOf(objects) => self.chosen_colors_of(objects),
            Amount::ColorsOf(objects) => self.total(
                objects,
                |scene, slot| color_count(scene.s.colors(scene.t, slot)),
                // A moved target's colors are its copiable values' (see CR 707.2).
                |known| known.copiable.map_or(0, |c| color_count(c.colors(self.t))),
            ),
            // See CR 702.164b. The card table admits it only of permanents that are still on the
            // battlefield, so nothing is read of one that has left.
            Amount::TotalToxic(objects) => self.total(
                objects,
                |scene, slot| i64::try_from(scene.s.total_toxic(scene.t, slot)).unwrap_or(i64::MAX),
                |_| 0,
            ),
            // See CR 123.8a: what the stickers print, whatever size the permanents have.
            Amount::StickerTotal { on, toughness } => self.total(
                *on,
                |scene, slot| scene.s.sticker_total(slot, toughness),
                |_| 0,
            ),
            // See CR 205.3m: the creature types of each, all of them for one that is every
            // creature type.
            Amount::CreatureTypesOf(objects) => {
                let count = |subtypes: vellum_kernel::subtypes::GameSubtypes| {
                    i64::try_from(subtypes.creature_type_count(self.t.subtypes()))
                        .unwrap_or(i64::MAX)
                };
                self.total(
                    objects,
                    |scene, slot| {
                        count(if scene.s.object(slot).on_battlefield() {
                            scene.s.derived(slot).subtypes
                        } else {
                            scene.s.copiable(slot).subtypes(scene.t)
                        })
                    },
                    |known| known.copiable.map_or(0, |c| count(c.subtypes(self.t))),
                )
            }
            // The check takes only a target, and a target that has left is an illegal one.
            Amount::NotedTypes(objects) => self.total(
                objects,
                |scene, slot| i64::try_from(scene.s.noted_type_count(slot)).unwrap_or(i64::MAX),
                |_| 0,
            ),
            // See CR 608.2h: the source as it last was, once it has left the battlefield.
            Amount::TypeWordCount(Objects::This) if self.objects(Objects::This).is_empty() => self
                .departed_this(|row| {
                    let words = row.type_word_count(self.t);
                    i64::try_from(words).unwrap_or(i64::MAX)
                }),
            Amount::GenericInCost(_) => self.generic_in_triggering_cost(),
            Amount::NameStickers { on, metric } => self.on_name_stickers(on, metric),
            // See CR 205.1: every supertype, card type and subtype. The card table admits it
            // only of the source and of targets, which are rechecked before the effect applies.
            Amount::TypeWordCount(objects) => self.total(
                objects,
                |scene, slot| {
                    let words = scene.s.type_word_count(scene.t, slot);
                    i64::try_from(words).unwrap_or(i64::MAX)
                },
                |_| 0,
            ),
            Amount::ManaValue(Objects::TriggeredOn) if self.triggered_on().is_none() => {
                self.departed_triggered_on_mana_value()
            }
            // The same of a spell a reflexive ability carries from that trigger.
            Amount::ManaValue(Objects::Carried) if self.carries_departed_spell() => {
                self.departed_triggered_on_mana_value()
            }
            Amount::ManaValue(objects) => self.mana_value_named(objects),
            // See CR 608.2h: "if it's no longer in that zone ... the effect uses the object's
            // last known information." An attacker that has left is read from the row kept
            // as it left.
            Amount::AllCounters(Objects::TriggeredOn) if self.triggered_on().is_none() => {
                self.departed_triggered_on(|row| row.counters.total().to_i64())
            }
            Amount::AllCounters(Objects::This) if self.objects(Objects::This).is_empty() => {
                self.departed_this(|row| row.counters.total().to_i64())
            }
            Amount::AllCounters(objects) => self.total(
                *objects,
                |scene, slot| scene.s.counters(slot).total().to_i64(),
                |known| known.counters.total().to_i64(),
            ),
            // See CR 608.2h: "if it's no longer in that zone ... the effect uses the object's
            // last known information." A source that has left contributes zero to the live
            // count, so only then do we need to look for its saved counters.
            Amount::Counters(objects, kind) => match self.total(
                objects,
                |scene, slot| scene.s.counters_of(slot, kind).to_i64(),
                |known| known.counters.get(kind).to_i64(),
            ) {
                0 if objects == Objects::This => self.departed_source_counters(kind),
                0 if objects == Objects::TriggeredOn => {
                    self.departed_triggered_on(|row| row.counters.get(kind).to_i64())
                }
                // "The number of arrow counters on Archery Training", once that Aura has left.
                0 if objects == Objects::Granter => (self.departed(objects))
                    .and_then(|granter| self.s.last_known(granter))
                    .map_or(0, |row| row.counters.get(kind).to_i64()),
                n => n,
            },
        })
    }

    /// How many permanents the filter accepts are attached to the recipient that
    /// [`vellum_card::Effect::DealDamageToEach`] is reading its amount for.
    #[cold]
    #[inline(never)]
    fn attached_to_recipient(&self, filter: Filter) -> i64 {
        let Some(recipient) = self.registers.each else {
            return 0;
        };
        let s = self.s;
        let attached = (s.battlefield().iter().copied())
            .filter(|&slot| s.object(slot).attached_to() == Some(recipient))
            .collect::<Bitboard<L::Slot>>();
        i64::from(self.passing(attached, filter).count())
    }

    /// The value of an [`Amount::If`]: its `then` while its condition holds, else its
    /// `otherwise`.
    #[cold]
    #[inline(never)]
    fn value_if(&self, amount: Amount) -> Result<i64, Full> {
        let Amount::If {
            condition,
            then,
            otherwise,
        } = amount
        else {
            return self.value(amount);
        };
        if self.try_holds(condition)? {
            self.value(*then)
        } else {
            self.value(*otherwise)
        }
    }

    /// The devotion of the players `players` names to `colors` ([CR 700.5]): "A player's
    /// devotion to [color 1] and [color 2] is equal to the number of mana symbols among the
    /// mana costs of permanents that player controls that are [color 1], [color 2], or both
    /// colors." Each symbol counts once, a hybrid symbol if either of its colors is one of
    /// `colors`. The costs are the permanents' copiable ones (see CR 700.5a), and a
    /// permanent's controller is the one the layers give it.
    ///
    /// [CR 700.5]: https://yawgatog.com/resources/magic-rules/#R7005
    #[cold]
    #[inline(never)]
    fn devotion(&self, players: Players, colors: Colors) -> i64 {
        let colors = self.words().colors_of(colors);
        let who = self.players(players);
        let extra_kind = self
            .t
            .rules_of(vellum_kernel::rule_changes::RuleKind::ExtraDevotion);
        let mut n: i64 = 0;
        for &slot in self.s.battlefield() {
            let controller = self.s.controller(slot);
            if who.contains(controller) {
                let mult = i64::try_from(self.s.multiplicity(slot)).unwrap_or(i64::MAX);
                let cost = self.s.copiable(slot).mana_cost(self.t);
                let symbols = i64::from(devotion_symbols(cost, colors));
                n = n.saturating_add(symbols.saturating_mul(mult));
            }
            if !extra_kind.is_empty() {
                for player in who.in_seat_order() {
                    let extra = self
                        .s
                        .extra_devotion_from(self.t, slot, extra_kind, controller, player);
                    n = n.saturating_add(i64::try_from(extra).unwrap_or(i64::MAX));
                }
            }
        }
        n
    }

    /// The value of `amount` as its instruction is reached (CR 608.2h), never less than zero
    /// ([CR 107.1b](https://yawgatog.com/resources/magic-rules/#R1071b)): "If a calculation
    /// that would determine the result of an effect yields a negative number, zero is used
    /// instead".
    pub fn amount(&self, amount: Amount) -> Result<L::Count, Full> {
        L::Count::try_from_i64(self.value(amount)?.max(0)).ok_or(Full::here())
    }

    /// The non-negative value of `amount` as a count of cards or choices (CR 608.2h, CR 107.1b),
    /// saturated at `u32::MAX` so a large dynamic value never stalls before comparing with the
    /// eligible zone.
    pub(crate) fn count_amount(&self, amount: Amount) -> Result<u32, Full> {
        Ok(u32::try_from(self.value(amount)?.max(0)).unwrap_or(u32::MAX))
    }

    /// Reads an amount for a caller whose instruction still takes a byte, such as choosing
    /// how many targets to allow.
    pub(crate) fn byte_amount(&self, amount: Amount) -> Result<u8, Full> {
        u8::try_from(self.value(amount)?.max(0)).map_err(|_| Full::here())
    }
}

/// The mana value of the permanent the cost of the spell `entry` returned to its owner's hand,
/// as it last existed on the battlefield, or of the card its kicker discarded, as it last was in
/// the hand (see [CR 608.2h]): "if it's no longer in that zone ...
/// the effect uses the object's last known information." An X in its mana cost counts as 0
/// (see CR 202.3e). Zero when no row was kept: the cost took neither.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn returned_mana_value<L: Layout>(
    s: &State<L>,
    t: &crate::table::GameTable,
    entry: &crate::state::StackEntry<L>,
) -> Result<L::Count, Full> {
    let value = entry
        .paid()
        .and_then(|object| s.last_known(object))
        .map_or(0, |row| known_mana_value(t, row));
    L::Count::try_from_i64(value).ok_or(Full::here())
}

/// The mana value of an object as it last existed, from the mana cost of its copiable values' face
/// up (see CR 202.3). A permanent has one face up, so no halves combine, but a split card discarded
/// from a hand had the cost of both (see CR 709.4b).
///
/// A nonmodal double-faced permanent with its back face up counts its front face's mana cost
/// (see CR 712.6d). A token has no card to count, so its mana value is 0.
#[allow(
    clippy::disallowed_methods,
    reason = "a permanent's last known mana value is that of the one face it had up"
)]
pub(crate) fn known_mana_value<L: Layout>(
    t: &crate::table::GameTable,
    row: &vellum_kernel::state::LastKnown<L>,
) -> i64 {
    let up = row.copiable.face(t);
    let cost = if !up.uses_front_mana_value() || row.is_token() || up.is_melded() {
        row.copiable.mana_cost(t).mana_value_with_x(0)
    } else {
        row.copiable.front_face(t).cost.mana_value_with_x(0)
    };
    i64::try_from(cost).unwrap_or(i64::MAX)
}

/// How many of the five colors `colors` has (see CR 105.2).
fn color_count(colors: vellum_card::Colors) -> i64 {
    i64::from(colors.0.count_ones())
}
