//! The amounts a target's filter may compare a characteristic with
//! ([`crate::StatValue::Amount`]): those the rules read as targets are chosen and as the ability
//! resolves (`vellum_rules`' `casting::targets::amounts`).

use crate::effect::{Amount, Comparison, Objects, PaidAmount, Players, Span, Tally};
use crate::filter::{Filter, StatValue};
use crate::ids::Zone;
use crate::mana::Kinds;
use crate::target::{TargetKind, TargetSpec};

use super::{Checked, Malformed, Scope};

impl Scope<'_> {
    /// Whether a target of the ability may be compared with `amount`:
    ///
    /// - "With mana value X or less ..., where X is the amount of mana spent to cast this
    ///   creature". The trigger carries the amount as it is put on the stack, for only an ability
    ///   that triggers as its source enters.
    /// - "With lesser mana value" or "with lesser toughness" than the object the ability
    ///   triggered on.
    /// - "With mana value less than or equal to the number of counters on that creature", the
    ///   object the ability triggered on: of every kind, or of one.
    /// - "With mana value equal to the number of coin counters on this artifact", of an ability
    ///   with a source.
    /// - "With mana value less than or equal to the number of permanent cards in your
    ///   graveyard": a count of your own graveyard, by printed characteristics.
    /// - "With power less than or equal to the amassed Army's power" or "with equal or lesser
    ///   mana value than that spell", in a reflexive or delayed ability that carries the number
    ///   or the object ([`Amount::Carried`], [`Objects::Carried`]; see CR 603.12).
    /// - "With mana value X or less ..., where X is the number of players you attacked this combat",
    ///   which an attack trigger carries.
    /// - "With power greater than or equal to your life total", of the controller of the spell or
    ///   ability.
    /// - "With mana value less than or equal to the number of counters among permanents you
    ///   control": the counters of every kind on the permanents that pass the filter.
    /// - "With mana value less than or equal to the amount of life you lost this turn" or
    ///   "the amount of life you gained this turn": the controller's turn tally.
    /// - "With power less than or equal to the highest number you noted for cards named [this
    ///   card]": what the controller noted while drafting.
    pub(super) const fn bounds_targets(self, amount: &Amount) -> bool {
        if matches!(
            amount,
            Amount::Paid(PaidAmount::ManaSpent(Objects::This) | PaidAmount::ColorsSpent)
        ) {
            self.ability.triggers_as_this_enters()
        } else if matches!(
            amount,
            Amount::ManaValue(Objects::TriggeredOn)
                | Amount::Toughness(Objects::TriggeredOn)
                | Amount::AllCounters(Objects::TriggeredOn)
                | Amount::Counters(Objects::TriggeredOn, _)
        ) {
            self.objects(&Objects::TriggeredOn).is_ok()
        } else if matches!(
            amount,
            Amount::Life(Players::You)
                | Amount::HighestNotedInDraft(_)
                | Amount::Tally(
                    Players::You,
                    Tally::LifeLost | Tally::LifeGained,
                    Span::ThisTurn
                )
        ) {
            true
        } else if matches!(
            amount,
            Amount::Carried
                | Amount::PlayersAttacked
                | Amount::Paid(PaidAmount::CrewPaymentCount)
                | Amount::ManaValue(Objects::Carried)
                | Amount::Power(Objects::Carried)
        ) {
            self.amount(amount).is_ok()
        } else if let Amount::WerePermanents(_) = amount {
            self.amount(amount).is_ok()
        } else if let Amount::Count(Objects::All {
            zone: Zone::Battlefield,
            filter,
        })
        | Amount::AllCounters(Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = amount
        {
            // "With power X or less, where X is the number of lands you control".
            filter.reads_amount().is_none() && filter.chosen_values() == 0
        } else if let Amount::Count(Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            filter,
        }) = amount
        {
            printed_only(filter)
        } else {
            // And "with toughness less than this creature's toughness".
            matches!(
                amount,
                Amount::Counters(Objects::This, _) | Amount::Toughness(Objects::This)
            ) && !matches!(self.ability.kind(), crate::AbilityKind::Spell)
        }
    }

    /// Checks the filter of a target that is no spell. Unlike a filter an effect reads
    /// ([`Scope::filter`]), it may ask for a value "equal to" an amount, or for an Aura other than
    /// its source ([`Filter::EnchantedByAnother`]).
    pub(super) const fn target_filter(self, filter: &Filter) -> Checked {
        if let Filter::Stat {
            cmp: Comparison::Equal,
            value: StatValue::Amount(amount),
            ..
        } = filter
        {
            return self.amount(amount);
        }
        if matches!(filter, Filter::EnchantedByAnother) {
            return Ok(());
        }
        // The reader passes either the player or the amount as X, so the other would be compared with
        // it: `TargetSpec::that_player_controls` keeps the player apart.
        if filter.reads_carried_player()
            && (filter.reads_amount().is_some() || filter.reads_source_power())
        {
            return Err(Malformed::NotYet(
                "a target filter with an amount beside a player that a trigger carries: say the player \
                 with `TargetSpec::that_player_controls`",
            ));
        }
        // The reader passes the source as X, so no other part may compare a number or a player.
        if filter.reads_names_from_source()
            && (filter.stat_values() > 0
                || filter.chosen_values() > 0
                || filter.reads_carried_player()
                || filter.reads_other_auras())
        {
            return Err(Malformed::NotYet(
                "a target with the source's name beside a number, a player or an Aura it is \
                 compared with",
            ));
        }
        let Filter::All(filters) = filter else {
            return self.sourced_target_filter(filter);
        };
        if filter.reads_amount().is_none() && !filter.reads_other_auras() {
            return self.sourced_target_filter(filter);
        }
        if filter.chosen_values() > 0 {
            return Err(Malformed::ChosenValues);
        }
        if filter.stat_values() > 1 {
            return Err(Malformed::TwoStatValues);
        }
        // The reader passes the source as X, so no other part may read a player or a name there.
        if filter.reads_other_auras() && (filter.reads_carried_player() || filter.compares_names())
        {
            return Err(Malformed::NotYet(
                "an Aura other than this beside a player or name that a trigger carries",
            ));
        }
        // An amount or another Aura takes the place of the object a block is with.
        if filter.reads_block_of_another() {
            return Err(Malformed::NotYet(
                "a block with the equipped creature beside an amount or another Aura",
            ));
        }
        let mut i = 0;
        while i < filters.len() {
            if let Err(malformed) = self.target_filter(&filters[i]) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }
}

/// Whether `filter` asks only for what is printed on a card's type line, or for nothing at all, as
/// "the number of cards in your graveyard" does.
const fn printed_only(filter: &Filter) -> bool {
    if let Filter::All(filters) = filter {
        let mut i = 0;
        while i < filters.len() {
            if !printed_only(&filters[i]) {
                return false;
            }
            i += 1;
        }
        return true;
    }
    matches!(
        filter,
        Filter::Any | Filter::Types(_) | Filter::Supertypes(_) | Filter::SubtypeWord(_)
    )
}

/// Whether every [`Kinds::ColorsOfMatchingInGraveyard`] term of `ability` asks only for what is
/// printed on a card's type line, which is what the rules read of a card in a graveyard.
pub(super) const fn graveyard_kinds_printed(ability: &crate::Ability) -> bool {
    let terms = ability.product();
    let mut i = 0;
    while i < terms.len() {
        if let Kinds::ColorsOfMatchingInGraveyard(filter) = terms[i].kinds
            && !printed_only(filter)
        {
            return false;
        }
        i += 1;
    }
    true
}

impl TargetSpec {
    /// Whether a printed total of `n` can be divided among these targets: at most `n` targets
    /// (each must get at least one), or X of them, where X is then no more than `n`
    /// (see CR 601.2d). A text that names fewer, "4 damage divided as you choose among one, two, or
    /// three target creatures" (Forked Lightning), requires one target and allows two or three.
    pub(super) const fn shares_fixed(self, n: u8) -> bool {
        !self.up_to_x
            && (self.exactly_x
                || self.count == n
                || (matches!(
                    self.kind,
                    TargetKind::PermanentOrPlayer | TargetKind::Permanent
                ) && self.required() == 1
                    && matches!(self.count, 2 | 3)
                    && self.count < n))
    }
}
