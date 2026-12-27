//! Layer inputs that static abilities and state triggers read besides the battlefield's own
//! changes ([`Inputs`]).
//!
//! Implements: none. Classifies which non-battlefield changes mark the layer results stale.

mod player_rules;

use vellum_card::{Ability, Amount, CounterKind, Face, LentFrom, Modification, Objects};

use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::condition::inputs_read;
use super::mentions::{
    mentions_attacking, mentions_block, mentions_counter, mentions_entered, mentions_tapped,
};
use super::{
    GraveyardScope, HandScope, exiled_you_own, graveyard_cards, greatest_graveyard_power,
    reads_counters, state_condition,
};
use player_rules::player_rule_condition;

/// What a face's static abilities read as the layers apply that no layer writes, one bit each: the
/// layer results are stale when one of these changes while a permanent on the battlefield reads it.
/// The battlefield's own changes (what is on it, its faces, its statuses and the effects that
/// apply) mark the results stale whatever the permanents read. The card table holds a set for each
/// face ([`crate::table::FaceFacts::inputs`]), and the recompute stores the union of those of the
/// permanents on the battlefield and of the abilities granted to them ([`Inputs::of_granted`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Inputs(u16);

impl Inputs {
    /// Nothing.
    pub const NONE: Inputs = Inputs(0);
    /// The counters of some kind on the permanent with the ability, which an "as long as"
    /// compares ([`super::reads_counters`] says which kinds), or a keyword counter
    /// that grants its ability in layer 6.
    pub const COUNTERS: Inputs = Inputs(1);
    /// The cards in graveyards, which an amount counts ([`vellum_card::Amount::Distinct`] of card
    /// types) or a lending ability reads ([`LentFrom::Graveyards`]).
    pub const GRAVEYARDS: Inputs = Inputs(2);
    /// Whether a permanent is tapped, which a filter or an "as long as" asks
    /// ([`vellum_card::Filter::Tapped`]): "untapped creatures you control get +0/+2".
    pub const TAPPED: Inputs = Inputs(4);
    /// A player's life total, which an "as long as" compares ([`vellum_card::Amount::Life`]):
    /// "as long as an opponent has 10 or less life", or an amount reads: "gets -X/-X, where X
    /// is your life total".
    pub const LIFE: Inputs = Inputs(8);
    /// The number of cards in a player's hand.
    pub const HAND: Inputs = Inputs(16);
    /// The cards exiled with a permanent (linked exile, [`LentFrom::ExiledWithThis`]).
    pub const LINKED: Inputs = Inputs(32);
    /// Whether any permanent has a counter of some kind, which a filter asks
    /// ([`vellum_card::Filter::WithCounter`]): "creatures you control with +1/+1 counters on them
    /// have ...", or how many the permanents a filter accepts have, which an amount counts
    /// ([`vellum_card::Amount::Counters`]).
    pub const ANY_COUNTERS: Inputs = Inputs(64);
    /// Whose turn it is, which an "as long as" asks ([`vellum_card::Condition::TurnOf`]):
    /// "during your turn, this is a 3/4 Ninja creature", or whether the permanent entered this
    /// turn ([`vellum_card::Condition::EnteredThisTurn`]).
    pub const TURN: Inputs = Inputs(128);
    /// How much unspent mana a player has, which an "as long as" compares
    /// ([`vellum_card::Amount::UnspentMana`]): "as long as you have six or more unspent mana".
    pub const UNSPENT_MANA: Inputs = Inputs(256);
    /// The cards in exile, which an amount counts: "power is equal to the number of cards you
    /// own in exile".
    pub const EXILE: Inputs = Inputs(512);
    /// Which step the turn is in, which an "as long as" asks
    /// ([`vellum_card::Condition::During`]): "during your end step, Warrior tokens you control
    /// have ...".
    pub const STEP: Inputs = Inputs(1024);
    /// The power of the cards exiled with a permanent, as [`Inputs::GRAVEYARD_POWER`].
    const LINKED_POWER: Inputs = Inputs(Inputs::LINKED.0 | Inputs::GRAVEYARD_POWER.0);
    /// The power of the cards in graveyards: which cards are there, and whatever a
    /// characteristic-defining ability of one of them counts.
    const GRAVEYARD_POWER: Inputs = Inputs(
        Inputs::GRAVEYARDS.0
            | Inputs::TAPPED.0
            | Inputs::LIFE.0
            | Inputs::HAND.0
            | Inputs::ANY_COUNTERS.0
            | Inputs::TURN.0
            | Inputs::EXILE.0,
    );

    /// Which creatures are attacking and which player each attacks, which a filter asks
    /// ([`vellum_card::Filter::Attacking`], [`vellum_card::Filter::AttackingPlayer`]),
    /// as in "attacking tokens you control have deathtouch", or an "as long as" asks of the
    /// creature a permanent is attached to: "as long as equipped creature is attacking"
    /// (see [CR 508.1k]): "Each chosen creature still controlled by the active player becomes an
    /// attacking creature. It remains an attacking creature until it's removed from combat or
    /// the combat phase ends, whichever comes first." A creature put onto the battlefield
    /// attacking is one too (see CR 508.4).
    ///
    /// [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
    pub const ATTACKERS: Inputs = Inputs(2048);
    /// The number of cards in the controller's library, which an "as long as" compares: "as long
    /// as there are no cards in your library".
    pub const LIBRARY: Inputs = Inputs(4096);
    /// Which creatures block which, which a filter asks
    /// ([`vellum_card::Filter::InCombatWith`]): "creatures blocking or blocked by this creature
    /// have lifelink", or which attackers are unblocked ([`vellum_card::Filter::Unblocked`]).
    pub const BLOCKS: Inputs = Inputs(8192);
    /// The counters a player has, which an "as long as" compares
    /// ([`vellum_card::Amount::PlayerCounters`]): "as long as an opponent has three or more
    /// poison counters".
    pub const PLAYER_COUNTERS: Inputs = Inputs(16384);
    /// The cards in graveyards have static abilities that work there
    /// ([`crate::elsewhere::in_graveyard`]), beside [`Inputs::GRAVEYARDS`]. A card put into a
    /// graveyard then takes a timestamp, by which the layers order its effect.
    pub const GRAVEYARD_STATICS: Inputs = Inputs(32768);

    /// Both sets' inputs.
    #[inline]
    #[must_use]
    pub const fn union(self, other: Inputs) -> Inputs {
        Inputs(self.0 | other.0)
    }

    /// Whether every input of `other` is in this set.
    #[inline]
    pub const fn contains(self, other: Inputs) -> bool {
        self.0 & other.0 == other.0
    }

    /// What the static abilities of `face` read that no layer writes, with what the
    /// conditions of its state triggers read ([`state_condition`]): a state trigger whose
    /// condition is [`super::watched`] is matched only after the layer results were stored,
    /// so a change in what it reads must mark them stale as a change in an "as long as" does.
    pub fn of(face: &Face) -> Inputs {
        let mut inputs = Inputs::NONE;
        for ability in face.abilities {
            if let Some(spec) = ability.layer()
                && ability.zones().contains(vellum_card::Zone::Battlefield)
            {
                inputs = inputs.union(Inputs::of_effect(spec));
            }
            if let Some(condition) =
                player_rule_condition(ability).or_else(|| state_condition(ability))
            {
                inputs = inputs.union(inputs_read(condition));
            }
            inputs = inputs.union(player_rules::of_defending_player(ability));
        }
        inputs
    }

    /// What the continuous effect of `ability`, one that a card grants, reads that no layer
    /// writes. The recompute adds this for each such ability it finds granted to a permanent,
    /// since the ability is on no face of a permanent ([`Inputs::of`]).
    ///
    /// [`State::layers_read_counters`] looks for an ability that reads its own permanent's
    /// counters on the permanent's face, where a granted one is not, so a granted one counts
    /// as reading those of any permanent.
    pub fn of_granted(ability: &Ability) -> Inputs {
        let inputs = (ability.layer())
            .map_or(Inputs::NONE, Inputs::of_effect)
            .union(player_rules::of_defending_player(ability));
        if inputs.contains(Inputs::COUNTERS) {
            inputs.union(Inputs::ANY_COUNTERS)
        } else {
            inputs
        }
    }

    /// What the layers read as they apply `spec` that no layer writes.
    #[allow(clippy::too_many_lines, reason = "one check for each input")]
    pub fn of_effect(spec: &vellum_card::LayerSpec) -> Inputs {
        let mut inputs = Inputs::NONE;
        if let Some(condition) = &spec.condition {
            inputs = inputs.union(inputs_read(condition));
        }
        let graveyards = spec.modifications.iter().any(|m| {
            m.pt_amounts().is_some_and(|(power, toughness)| {
                power.is_some_and(reads_graveyards) || toughness.is_some_and(reads_graveyards)
            }) || matches!(
                m,
                Modification::Lend(lent) if matches!(lent.from, LentFrom::Graveyards(_))
            ) || matches!(
                m,
                Modification::BorrowKeywords {
                    from: LentFrom::Graveyards(_),
                    ..
                } | Modification::BorrowProtection(LentFrom::Graveyards(_))
            )
        });
        if graveyards {
            inputs = inputs.union(Inputs::GRAVEYARDS);
        }
        // "Gets -X/-X, where X is your life total": only such a face makes a life change
        // mark the results stale.
        if spec.modifications.iter().any(|m| {
            m.pt_amounts().is_some_and(|(power, toughness)| {
                power.is_some_and(reads_life) || toughness.is_some_and(reads_life)
            })
        }) {
            inputs = inputs.union(Inputs::LIFE);
        }
        // "+X/+0, where X is the life you've lost this turn": the beginning of a turn
        // changes it, and so does each change in a tally while the layers read one
        // ([`crate::trackers::Tallies::in_layers`]).
        if spec.modifications.iter().any(|m| {
            m.pt_amounts().is_some_and(|(power, toughness)| {
                power.is_some_and(reads_tally) || toughness.is_some_and(reads_tally)
            })
        }) {
            inputs = inputs.union(Inputs::TURN);
        }
        // "Gets -1/-1 for each card in the chosen player's hand": a hand change marks
        // the results stale while a permanent reads it.
        if spec.modifications.iter().any(|m| {
            m.pt_amounts().is_some_and(|(power, toughness)| {
                power.is_some_and(reads_hand) || toughness.is_some_and(reads_hand)
            })
        }) {
            inputs = inputs.union(Inputs::HAND);
        }
        // "The number of cards you own in exile": a move into or out of exile marks the
        // results stale while a permanent reads it.
        if spec.modifications.iter().any(|m| {
            m.pt_amounts().is_some_and(|(power, toughness)| {
                power.is_some_and(reads_exile) || toughness.is_some_and(reads_exile)
            })
        }) {
            inputs = inputs.union(Inputs::EXILE);
        }
        // "Power is equal to the total power of the exiled cards used to craft it".
        for (power, toughness) in spec.modifications.iter().filter_map(|m| m.pt_amounts()) {
            for amount in [power, toughness].into_iter().flatten() {
                inputs = inputs.union(linked_inputs(amount));
            }
        }
        // "Gets +1/+0 for each tapped creature you control", "power is equal to the number
        // of +1/+1 counters on lands you control": a permanent tapped or untapped, and a
        // counter's change on any permanent, mark the results stale while an amount
        // reads them.
        let amounts = || {
            (spec.modifications.iter())
                .filter_map(|m| m.pt_amounts())
                .flat_map(|(power, toughness)| [power, toughness])
                .flatten()
        };
        if amounts().any(|amount| amount_mentions(amount, mentions_tapped)) {
            inputs = inputs.union(Inputs::TAPPED);
        }
        if amounts().any(|amount| {
            amount_mentions(amount, mentions_counter) || counts_others_counters(amount)
        }) {
            inputs = inputs.union(Inputs::ANY_COUNTERS);
        }
        if counts_own_counters(spec, None) {
            inputs = inputs.union(Inputs::COUNTERS);
        }
        if spec.modifications.iter().any(|m| {
            matches!(
                m,
                Modification::Lend(lent) if matches!(
                    lent.from,
                    LentFrom::ChosenPermanent | LentFrom::ExiledWithThis(_) | LentFrom::LastChosen
                )
            ) || matches!(
                m,
                Modification::BorrowKeywords {
                    from: LentFrom::ExiledWithThis(_) | LentFrom::LastChosen,
                    ..
                } | Modification::BorrowProtection(
                    LentFrom::ExiledWithThis(_) | LentFrom::LastChosen
                )
            )
        }) {
            inputs = inputs.union(Inputs::LINKED);
        }
        if affected_mentions(spec.affected, mentions_tapped) {
            inputs = inputs.union(Inputs::TAPPED);
        }
        if affected_mentions(spec.affected, mentions_counter) {
            inputs = inputs.union(Inputs::ANY_COUNTERS);
        }
        if reads_attackers(spec) {
            inputs = inputs.union(Inputs::ATTACKERS);
        }
        if reads_blocks(spec) {
            inputs = inputs.union(Inputs::BLOCKS);
        }
        if reads_entries(spec) {
            inputs = inputs.union(Inputs::TURN);
        }
        inputs
    }
}

/// Whether the layers read which creatures are attacking as they apply `spec`: to find what it
/// affects, for its "as long as" or for an amount.
fn reads_attackers(spec: &vellum_card::LayerSpec) -> bool {
    affected_mentions(spec.affected, mentions_attacking)
        || (spec.condition.as_ref())
            .is_some_and(|condition| inputs_read(condition).contains(Inputs::ATTACKERS))
        || (spec.modifications.iter())
            .filter_map(|m| m.pt_amounts())
            .flat_map(|(power, toughness)| [power, toughness])
            .flatten()
            .any(|amount| amount_mentions(amount, mentions_attacking))
}

/// Whether the layers read [`Inputs::BLOCKS`] as they apply `spec`: to find what it affects, for its
/// "as long as" or for an amount.
fn reads_blocks(spec: &vellum_card::LayerSpec) -> bool {
    affected_mentions(spec.affected, mentions_block)
        || (spec.condition.as_ref())
            .is_some_and(|condition| inputs_read(condition).contains(Inputs::BLOCKS))
        || (spec.modifications.iter())
            .filter_map(|m| m.pt_amounts())
            .flat_map(|(power, toughness)| [power, toughness])
            .flatten()
            .any(|amount| amount_mentions(amount, mentions_block))
}

/// Whether the layers read which permanents entered this turn as they apply `spec`: to find what
/// it affects, for its "as long as" or for an amount. The beginning of a turn changes the answer.
fn reads_entries(spec: &vellum_card::LayerSpec) -> bool {
    affected_mentions(spec.affected, mentions_entered)
        || (spec.condition.as_ref())
            .is_some_and(|condition| super::condition::reads_filter(condition, mentions_entered))
        || (spec.modifications.iter())
            .filter_map(|m| m.pt_amounts())
            .flat_map(|(power, toughness)| [power, toughness])
            .flatten()
            .any(|amount| amount_mentions(amount, mentions_entered))
}

/// Whether `affected`'s filter satisfies `mentions`.
fn affected_mentions(affected: Objects, mentions: fn(vellum_card::Filter) -> bool) -> bool {
    matches!(
        affected,
        Objects::All { filter, .. } | Objects::Everywhere(filter) if mentions(filter)
    ) || matches!(
        affected,
        Objects::Other(&Objects::All { filter, .. }) if mentions(filter)
    )
}

/// Whether a filter inside `amount` satisfies `mentions`.
fn amount_mentions(amount: &Amount, mentions: fn(vellum_card::Filter) -> bool) -> bool {
    let mut found = false;
    amount.walk(&mut |node| {
        found |= matches!(node, vellum_card::Node::Filter(filter) if mentions(*filter));
    });
    found
}

/// Whether the layers' reading of `amount` counts the counters on the permanents a filter
/// accepts ([`Amount::Counters`] of [`Objects::All`]), or those on the permanent that the one
/// with the ability is attached to ([`Amount::AllCounters`] of [`Objects::AttachedTo`]).
fn counts_others_counters(amount: &Amount) -> bool {
    let mut found = false;
    amount.walk(&mut |node| {
        found |= matches!(
            node,
            vellum_card::Node::Amount(
                Amount::Counters(Objects::All { .. } | Objects::Those, _)
                    | Amount::AllCounters(Objects::AttachedTo)
            )
        );
    });
    found
}

/// Whether a part of `spec` changes power and toughness by the counters on the permanent with
/// the ability ([`Amount::Counters`] of [`Objects::This`]), of `kind` or of any kind for none:
/// "equipped creature gets +1/+1 for each +1/+1 counter on this Equipment".
fn counts_own_counters(spec: &vellum_card::LayerSpec, kind: Option<CounterKind>) -> bool {
    fn counts(amount: &Amount, kind: Option<CounterKind>) -> bool {
        match *amount {
            Amount::Counters(Objects::This, k) => kind.is_none_or(|kind| kind == k),
            Amount::Times(_, amount)
            | Amount::Plus(_, amount)
            | Amount::AtMost(_, amount)
            | Amount::DividedBy { of: amount, .. }
            | Amount::Half { of: amount, .. }
            | Amount::Fraction { of: amount, .. } => counts(amount, kind),
            Amount::Sum(a, b) => counts(a, kind) || counts(b, kind),
            Amount::Fixed(_)
            | Amount::X
            | Amount::ThatMany
            | Amount::CountersPaid
            | Amount::TotalPowerPaid
            | Amount::KeptOnTop
            | Amount::DestroyedThisWay
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::Count(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::ColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::ModesChosen
            | Amount::ChosenNumber
            | Amount::PlayerCounters(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::ColorsSpent
            | Amount::ColorsSpentOf(_)
            | Amount::ActivationColorsSpent
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentFromType { .. }
            | Amount::SnowManaSpent
            | Amount::ManaSpentOnEntrants
            | Amount::WereAttached(_)
            | Amount::ColorSpent(..)
            | Amount::ManaSpent(_)
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::DamageTakenThisTurn(_)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::CrewersThisTurn
            | Amount::Difference(..)
            | Amount::Greatest(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Devoured(_)
            | Amount::TimesMutated(_)
            | Amount::Divided { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::Fewest(..) => false,
        }
    }
    spec.modifications.iter().any(|m| {
        m.pt_amounts().is_some_and(|(power, toughness)| {
            power.is_some_and(|p| counts(p, kind)) || toughness.is_some_and(|t| counts(t, kind))
        })
    })
}

/// Whether the layers' reading of `amount` reads a turn tally ([`Amount::Tally`]).
fn reads_tally(amount: &Amount) -> bool {
    let mut found = false;
    amount.walk(&mut |node| {
        found |= matches!(node, vellum_card::Node::Amount(Amount::Tally(..)));
    });
    found
}

/// Whether the layers' reading of `amount` counts cards in exile.
fn reads_exile(amount: &Amount) -> bool {
    let mut found = false;
    amount.walk(&mut |node| {
        found |= matches!(
            node,
            vellum_card::Node::Amount(Amount::Count(objects))
                if exiled_you_own(objects).is_some() || crate::filter::foretold_you_own(objects)
        );
    });
    found
}

/// What the layers read as they read the cards exiled with a permanent, or the power of cards in
/// graveyards, in `amount`: which cards those are, and for their power everything a characteristic-defining ability of one of them
/// may count, since it works in exile too (see [CR 604.3]): "Characteristic-defining abilities
/// function in all zones."
///
/// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
fn linked_inputs(amount: &Amount) -> Inputs {
    let mut inputs = Inputs::NONE;
    amount.walk(&mut |node| {
        if let vellum_card::Node::Amount(Amount::Power(Objects::ExiledWithThis)) = node {
            inputs = inputs.union(Inputs::LINKED_POWER);
        } else if let vellum_card::Node::Amount(amount) = node
            && greatest_graveyard_power(amount).is_some()
        {
            inputs = inputs.union(Inputs::GRAVEYARD_POWER);
        } else if let vellum_card::Node::Amount(
            Amount::Distinct(_, Objects::ExiledWithThis) | Amount::Count(Objects::ExiledWithThis),
        ) = node
        {
            inputs = inputs.union(Inputs::LINKED);
        }
    });
    inputs
}

/// Whether the layers' reading of `amount` reads a life total.
fn reads_life(amount: &Amount) -> bool {
    match amount {
        Amount::Life(_) => true,
        Amount::Times(_, amount)
        | Amount::Plus(_, amount)
        | Amount::AtMost(_, amount)
        | Amount::DividedBy { of: amount, .. }
        | Amount::Half { of: amount, .. }
        | Amount::Fraction { of: amount, .. }
        | Amount::Most(_, amount) => reads_life(amount),
        Amount::Sum(a, b) | Amount::Difference(a, b) => reads_life(a) || reads_life(b),
        Amount::Fixed(_)
        | Amount::X
        | Amount::ThatMany
        | Amount::CountersPaid
        | Amount::TotalPowerPaid
        | Amount::KeptOnTop
        | Amount::DestroyedThisWay
        | Amount::Carried
        | Amount::ThoseOf(_)
        | Amount::Count(_)
        | Amount::Power(_)
        | Amount::Toughness(_)
        | Amount::Devoured(_)
        | Amount::TimesMutated(_)
        | Amount::Divided { .. }
        | Amount::PlayersAttacked
        | Amount::UnspentMana(_)
        | Amount::ExcessDamage(_)
        | Amount::GreatestSharingCreatureType(_)
        | Amount::AbilitiesAmong(..)
        | Amount::UnlockedDoors(_)
        | Amount::ManaValue(_)
        | Amount::TotalToxic(_)
        | Amount::ColorsOf(_)
        | Amount::CreatureTypesOf(_)
        | Amount::Counters(..)
        | Amount::AllCounters(_)
        | Amount::BasePower(_)
        | Amount::OfEach(_)
        | Amount::PlayerCounters(..)
        | Amount::Fewest(..)
        | Amount::PlayersWithMore(..)
        | Amount::PlayersWho(..)
        | Amount::Devotion { .. }
        | Amount::If { .. }
        | Amount::Speed(_)
        | Amount::CompletedDungeonsDistinct(_)
        | Amount::PlayerCount(_)
        | Amount::NotedLifeTotal(_)
        | Amount::StartingLife(_)
        | Amount::Tally(..)
        | Amount::TimesResolvedThisTurn
        | Amount::SpellsCastBefore
        | Amount::YourInstantsAndSorceriesCastBefore
        | Amount::ModesChosen
        | Amount::ChosenNumber
        | Amount::TimesReplicated
        | Amount::TimesKicked
        | Amount::DamageTakenThisTurn(_)
        | Amount::DamageBySourceThisTurn(_)
        | Amount::AttacksThisTurn(_)
        | Amount::DamageDealtByThisToPlayerThisTurn(_)
        | Amount::AsCast(_)
        | Amount::CrewersThisTurn
        | Amount::ColorsSpent
        | Amount::ColorsSpentOf(_)
        | Amount::ActivationColorsSpent
        | Amount::ManaSpentFrom { .. }
        | Amount::ManaSpentFromType { .. }
        | Amount::SnowManaSpent
        | Amount::ManaSpentOnEntrants
        | Amount::WereAttached(_)
        | Amount::ColorSpent(..)
        | Amount::ManaSpent(_)
        | Amount::Greatest(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => false,
    }
}

/// Whether the layers' reading of `amount` counts the cards in a hand.
fn reads_hand(amount: &Amount) -> bool {
    match amount {
        Amount::Count(objects) if HandScope::of(objects).is_some() => true,
        Amount::Times(_, amount)
        | Amount::Plus(_, amount)
        | Amount::AtMost(_, amount)
        | Amount::DividedBy { of: amount, .. }
        | Amount::Half { of: amount, .. }
        | Amount::Fraction { of: amount, .. } => reads_hand(amount),
        Amount::Sum(a, b) => reads_hand(a) || reads_hand(b),
        Amount::Fixed(_)
        | Amount::X
        | Amount::ThatMany
        | Amount::CountersPaid
        | Amount::TotalPowerPaid
        | Amount::KeptOnTop
        | Amount::DestroyedThisWay
        | Amount::Carried
        | Amount::ThoseOf(_)
        | Amount::Count(_)
        | Amount::Power(_)
        | Amount::Toughness(_)
        | Amount::Devoured(_)
        | Amount::TimesMutated(_)
        | Amount::Divided { .. }
        | Amount::PlayersAttacked
        | Amount::UnspentMana(_)
        | Amount::ExcessDamage(_)
        | Amount::GreatestSharingCreatureType(_)
        | Amount::AbilitiesAmong(..)
        | Amount::UnlockedDoors(_)
        | Amount::ManaValue(_)
        | Amount::TotalToxic(_)
        | Amount::ColorsOf(_)
        | Amount::CreatureTypesOf(_)
        | Amount::Counters(..)
        | Amount::AllCounters(_)
        | Amount::BasePower(_)
        | Amount::OfEach(_)
        | Amount::PlayerCounters(..)
        | Amount::Life(_)
        | Amount::Most(..)
        | Amount::Fewest(..)
        | Amount::PlayersWithMore(..)
        | Amount::PlayersWho(..)
        | Amount::Devotion { .. }
        | Amount::If { .. }
        | Amount::Speed(_)
        | Amount::CompletedDungeonsDistinct(_)
        | Amount::PlayerCount(_)
        | Amount::NotedLifeTotal(_)
        | Amount::StartingLife(_)
        | Amount::Tally(..)
        | Amount::TimesResolvedThisTurn
        | Amount::SpellsCastBefore
        | Amount::YourInstantsAndSorceriesCastBefore
        | Amount::ModesChosen
        | Amount::ChosenNumber
        | Amount::TimesReplicated
        | Amount::TimesKicked
        | Amount::DamageTakenThisTurn(_)
        | Amount::DamageBySourceThisTurn(_)
        | Amount::AttacksThisTurn(_)
        | Amount::DamageDealtByThisToPlayerThisTurn(_)
        | Amount::AsCast(_)
        | Amount::CrewersThisTurn
        | Amount::Difference(..)
        | Amount::ColorsSpent
        | Amount::ColorsSpentOf(_)
        | Amount::ActivationColorsSpent
        | Amount::ManaSpentFrom { .. }
        | Amount::ManaSpentFromType { .. }
        | Amount::SnowManaSpent
        | Amount::ManaSpentOnEntrants
        | Amount::WereAttached(_)
        | Amount::ColorSpent(..)
        | Amount::ManaSpent(_)
        | Amount::Greatest(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => false,
    }
}

/// Whether the layers' reading of `amount` counts cards in graveyards.
fn reads_graveyards(amount: &Amount) -> bool {
    match amount {
        Amount::Count(objects) | Amount::Greatest(vellum_card::Stat::ManaValue, objects) => {
            graveyard_cards(objects).is_some()
        }
        Amount::Distinct(vellum_card::Quality::CardType, objects) => {
            GraveyardScope::of(objects).is_some()
        }
        Amount::Times(_, amount)
        | Amount::Plus(_, amount)
        | Amount::AtMost(_, amount)
        | Amount::DividedBy { of: amount, .. }
        | Amount::Half { of: amount, .. }
        | Amount::Fraction { of: amount, .. } => reads_graveyards(amount),
        Amount::Sum(a, b) => reads_graveyards(a) || reads_graveyards(b),
        Amount::Fixed(_)
        | Amount::X
        | Amount::ThatMany
        | Amount::CountersPaid
        | Amount::TotalPowerPaid
        | Amount::KeptOnTop
        | Amount::DestroyedThisWay
        | Amount::Carried
        | Amount::ThoseOf(_)
        | Amount::Power(_)
        | Amount::Toughness(_)
        | Amount::Devoured(_)
        | Amount::TimesMutated(_)
        | Amount::Divided { .. }
        | Amount::PlayersAttacked
        | Amount::UnspentMana(_)
        | Amount::ExcessDamage(_)
        | Amount::GreatestSharingCreatureType(_)
        | Amount::AbilitiesAmong(..)
        | Amount::UnlockedDoors(_)
        | Amount::ManaValue(_)
        | Amount::TotalToxic(_)
        | Amount::ColorsOf(_)
        | Amount::CreatureTypesOf(_)
        | Amount::Counters(..)
        | Amount::AllCounters(_)
        | Amount::BasePower(_)
        | Amount::OfEach(_)
        | Amount::PlayerCounters(..)
        | Amount::Life(_)
        | Amount::Most(..)
        | Amount::Fewest(..)
        | Amount::PlayersWithMore(..)
        | Amount::PlayersWho(..)
        | Amount::Devotion { .. }
        | Amount::If { .. }
        | Amount::Speed(_)
        | Amount::CompletedDungeonsDistinct(_)
        | Amount::PlayerCount(_)
        | Amount::NotedLifeTotal(_)
        | Amount::StartingLife(_)
        | Amount::Tally(..)
        | Amount::TimesResolvedThisTurn
        | Amount::SpellsCastBefore
        | Amount::YourInstantsAndSorceriesCastBefore
        | Amount::ModesChosen
        | Amount::ChosenNumber
        | Amount::TimesReplicated
        | Amount::TimesKicked
        | Amount::DamageTakenThisTurn(_)
        | Amount::DamageBySourceThisTurn(_)
        | Amount::AttacksThisTurn(_)
        | Amount::DamageDealtByThisToPlayerThisTurn(_)
        | Amount::AsCast(_)
        | Amount::CrewersThisTurn
        | Amount::Difference(..)
        | Amount::ColorsSpent
        | Amount::ColorsSpentOf(_)
        | Amount::ActivationColorsSpent
        | Amount::ManaSpentFrom { .. }
        | Amount::ManaSpentFromType { .. }
        | Amount::SnowManaSpent
        | Amount::ManaSpentOnEntrants
        | Amount::WereAttached(_)
        | Amount::ColorSpent(..)
        | Amount::ManaSpent(_)
        | Amount::Greatest(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => false,
    }
}

impl<L: Layout> State<L> {
    /// Whether a change in the number of `kind` counters on the object in `slot` can change
    /// a layer result, so that the counter mutators mark the results stale
    /// ([`State::add_counters`]). Only +1/+1 and -1/-1 counters modify power and toughness
    /// (see [CR 613.4c]): "Effects and counters that modify power and/or toughness ... are
    /// applied". Keyword counters add abilities in layer 6 (see CR 613.1f). Other counters
    /// matter when an ability filters by counters ([`Inputs::ANY_COUNTERS`]), or when their
    /// own permanent has an "as long as" that compares their kind, or a change by an amount
    /// that counts them ([`Inputs::COUNTERS`]).
    ///
    /// A state trigger's condition that compares the kind counts as such an "as long as"
    /// ([`super::watched`]).
    ///
    /// [CR 613.4c]: https://yawgatog.com/resources/magic-rules/#R6134c
    #[inline]
    pub fn layers_read_counters(&self, t: &GameTable, slot: L::Slot, kind: CounterKind) -> bool {
        matches!(kind, CounterKind::PlusOne | CounterKind::MinusOne)
            || kind.pt_change().is_some()
            || !self.object(slot).on_battlefield()
            || self.layer_inputs.contains(Inputs::ANY_COUNTERS)
            || (self.layer_inputs.contains(Inputs::COUNTERS)
                && ((t.can(crate::table::Capability::KeywordCounters) && kind.is_keyword())
                    || self.definition(slot).face(t).abilities.iter().any(|a| {
                        a.layer()
                            .and_then(|spec| spec.condition.as_ref())
                            .or_else(|| player_rule_condition(a))
                            .or_else(|| state_condition(a))
                            .is_some_and(|condition| reads_counters(condition, kind))
                            || a.layer()
                                .is_some_and(|spec| counts_own_counters(spec, Some(kind)))
                    })))
    }

    /// Whether a card moving into or out of a graveyard can change a layer result: whether
    /// a permanent on the battlefield counts the cards in graveyards
    /// ([`Inputs::GRAVEYARDS`]).
    #[inline]
    pub(crate) fn layers_read_graveyards(&self) -> bool {
        self.layer_inputs.contains(Inputs::GRAVEYARDS)
    }

    /// Marks the layer results stale for the card in `slot`, just put into a graveyard, if they
    /// read graveyards. In a game whose cards have static abilities that work there it takes a
    /// timestamp as well (see CR 613.7d).
    #[inline]
    pub(crate) fn entered_graveyard(&mut self, slot: L::Slot) {
        if self.layers_read_graveyards() {
            self.flags.derived_dirty = true;
            if self.layer_inputs.contains(Inputs::GRAVEYARD_STATICS) {
                let timestamp = self.take_timestamp();
                self.object_mut(slot).timestamp = timestamp;
            }
        }
    }

    /// The cards in graveyards if the layers compare their timestamps
    /// ([`Inputs::GRAVEYARD_STATICS`]).
    pub(crate) fn timestamped_in_graveyards(&self) -> crate::bitboard::Bitboard<L::Slot> {
        if self.layer_inputs.contains(Inputs::GRAVEYARD_STATICS) {
            self.in_zone(vellum_card::Zone::Graveyard)
        } else {
            crate::bitboard::Bitboard::EMPTY
        }
    }

    /// Whether a card moving into or out of a hand can change a layer result.
    pub fn layers_read_hands(&self) -> bool {
        self.layer_inputs.contains(Inputs::HAND)
    }

    /// Whether a card moving into or out of a library can change a layer result
    /// ([`Inputs::LIBRARY`]).
    #[inline]
    pub(crate) fn layers_read_libraries(&self) -> bool {
        self.layer_inputs.contains(Inputs::LIBRARY)
    }

    /// Whether a card joining or leaving the cards exiled with a permanent can change a layer
    /// result ([`Inputs::LINKED`]).
    #[inline]
    pub(crate) fn layers_read_linked(&self) -> bool {
        self.layer_inputs.contains(Inputs::LINKED)
    }

    /// Whether a card entering exile can change a layer result ([`Inputs::EXILE`]). A card is
    /// linked to the permanent that exiled it afterwards.
    #[inline]
    pub(crate) fn layers_read_exile(&self) -> bool {
        self.layer_inputs.contains(Inputs::EXILE)
    }

    /// Whether a card leaving exile can change a layer result: a permanent counts the cards in
    /// exile, or reads those exiled with it.
    #[inline]
    pub(crate) fn layers_read_leaving_exile(&self) -> bool {
        self.layer_inputs.0 & Inputs::EXILE.union(Inputs::LINKED).0 != 0
    }
}
