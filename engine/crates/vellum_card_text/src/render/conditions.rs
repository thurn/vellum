//! Templates for conditions, including the phrases that compare two amounts.

use super::Ctx;
use super::filters::{Kind, zone_name};
use super::words::{be, how_many, list, starting, with_article};
use crate::effect::{Amount, Comparison, Condition, Objects, Players, Quality};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{TurnPhase, TurnPoint};
use designations::holding;
pub(super) use designations::{taking, time_of_day};
use turn_history::cast_zone;
pub(super) use turn_history::from_where;

/// Echo's intervening "if" (CR 702.30a).
const ECHO_DUE: &str =
    "this permanent came under your control since the beginning of your last upkeep";

pub(in crate::render) mod controls;
mod counters;
mod designations;
mod fewest;
mod has;
mod is;
mod moved;
mod players_who;
mod tally;
mod this_way;
mod turn_history;
mod turns;
mod whole_zone;
mod without_you;
use moved::cast_from_outside_the_hand;
use turns::{first_of_turn, invert_comparison};
use whole_zone::whole_zone;
pub(super) use without_you::without_you;

impl Ctx {
    fn is_a_spell(&self) -> bool {
        self.face.is_some_and(crate::Face::is_instant_or_sorcery)
    }

    /// A condition, as it follows "if" or "as long as": "you do", "it was kicked", "an
    /// opponent controls more lands than you", "there are five or more cards in your
    /// graveyard".
    #[allow(clippy::too_many_lines)] // One arm per condition, each a line or few.
    pub(super) fn condition(&mut self, condition: Condition) -> String {
        if let Some(text) = self.another_than_those_and_this(condition) {
            return text;
        }
        match condition {
            Condition::AbilityNotUsedThisTurn => {
                "you haven't added mana with this ability this turn".to_owned()
            }
            Condition::Did | Condition::DidEach => "you do".to_owned(),
            Condition::DealtDamageToPlayer => "a player is dealt damage this way".to_owned(),
            Condition::EchoDue => ECHO_DUE.to_owned(),
            Condition::TributeNotPaid => "tribute wasn't paid".to_owned(),
            Condition::ItIs(time) => format!("it's {}", time_of_day(time)),
            Condition::Paid(kind) => self.paid_condition(kind, true),
            Condition::WasCastWith(objects, kind) => self.was_cast_with(objects, kind, true),
            // A spell is named: "if {W} was spent to cast this spell".
            Condition::SpentMana(cost) => {
                let object = if self.is_a_spell() { &self.this } else { "it" };
                format!(
                    "{} was spent to cast {object}",
                    super::words::mana_text(cost)
                )
            }
            Condition::Compare(left, comparison, right) => self.compare(left, comparison, right),
            Condition::Is(objects, Filter::AttackedThisTurn) => {
                format!("{} attacked this turn", self.objects(objects))
            }
            // "If another Desert was returned this way": the permanent returned is another one.
            Condition::Is(Objects::Other(&Objects::Those), filter)
                if self.done_this_way == Some("returned") =>
            {
                let kind = super::filters::Kind::Permanent;
                let noun = self.noun(filter, kind).singular(kind);
                format!("another {noun} was returned this way")
            }
            Condition::Is(objects, Filter::AttackedThisCombat) => {
                format!("{} attacked this combat", self.objects(objects))
            }
            Condition::Is(objects, filter) => self.is_condition(objects, filter),
            Condition::CardIs(objects, filter) => self.card_is(objects, filter, true),
            Condition::FirstCountersThisTurn(_) => {
                "it's the first time counters have been put on that creature this turn".to_owned()
            }
            Condition::PutCounterThisTurn(who, what, kind) => {
                self.put_counter(who, what, kind, true)
            }
            Condition::EnteredThisTurn(objects) => {
                format!("{} entered this turn", self.objects(objects))
            }
            Condition::OnBattlefield(objects) => {
                let what = self.condition_subject(objects);
                format!(
                    "{} on the battlefield",
                    be(&what, self.is_plural(objects), true)
                )
            }
            // What an earlier instruction moved is asked about as it was: "if it was a token".
            Condition::Token(Objects::Those) => "it was a token".to_owned(),
            Condition::Token(objects) => {
                let what = self.objects(objects);
                format!("{} a token", be(&what, false, true))
            }
            Condition::Cast(objects) => {
                format!("you cast {}", self.condition_subject(objects))
            }
            // An instant or sorcery asks of itself in the passive voice.
            Condition::CastFrom(Objects::This, Zone::Graveyard) if self.is_a_spell() => {
                "this spell was cast from a graveyard".to_owned()
            }
            Condition::CastFrom(objects, zone) => {
                let what = self.condition_subject(objects);
                format!("you cast {what} from {}", cast_zone(zone))
            }
            Condition::EnteredOrCastFromYour(zone) => {
                let from = cast_zone(zone);
                format!("it entered from {from} or you cast it from {from}")
            }
            Condition::Any(parts) if cast_from_outside_the_hand(parts) => {
                if self.is_a_spell() {
                    "this spell was cast from anywhere other than your hand".to_owned()
                } else {
                    let what = self.condition_subject(Objects::This);
                    format!("you cast {what} from anywhere other than your hand")
                }
            }
            Condition::YouDiscarded(objects) => {
                format!(
                    "you discarded {} this turn",
                    self.condition_subject(objects)
                )
            }
            Condition::Monstrous(objects) => self.designated(objects, "monstrous", true),
            Condition::Renowned(objects) => self.designated(objects, "renowned", true),
            Condition::Paired(objects) => self.paired(objects, true),
            Condition::WasControlledBy(o, p) => self.was_controlled(o, p, true),
            Condition::AnyWasControlledBy(o, p) => self.any_was_controlled(o, p, true),
            Condition::WonFlip => "you win the flip".to_owned(),
            Condition::WonClash => "you win".to_owned(),
            Condition::HasChosenName(Objects::Those) if self.done_this_way.is_some() => format!(
                "a card with the chosen name was {} this way",
                self.done_this_way.unwrap_or_default()
            ),
            // At least one of them: "one of them has the chosen name".
            Condition::HasChosenName(objects) => {
                let what = self.objects(objects);
                if self.is_plural(objects) {
                    format!("one of {what} has the chosen name")
                } else {
                    format!("{what} has the chosen name")
                }
            }
            Condition::BentAll(players) => self.done_all_four(players, true),
            Condition::FaceDownPlay(players) => self.face_down_play(players, true),
            Condition::DrewInDrawStep(players) => format!(
                "{} drew a card in their draw step this turn",
                self.player(players)
            ),
            Condition::TurnOf(players) => format!("it's {} turn", self.possessive(players)),
            Condition::BeenAttackedThisStep(players) => self.been_attacked(players, false),
            Condition::During {
                turn: Some(players),
                point: TurnPoint::Phase(TurnPhase::Main),
            } => format!("it's {} main phase", self.possessive(players)),
            Condition::During {
                turn: Some(players),
                point: TurnPoint::Phase(TurnPhase::Combat),
            } => format!("it's {} combat phase", self.possessive(players)),
            Condition::During { turn, point } => format!("it's {}", self.during(turn, point)),
            Condition::FirstOfTurn(step) => format!("it's {}", first_of_turn(step)),
            Condition::StartingPlayer(players) => {
                format!(
                    "{} the starting player",
                    starting(&self.player(players), true)
                )
            }
            Condition::Holds(players, designation) => {
                let you = players == Players::You;
                holding(&self.player(players), designation, you, true)
            }
            Condition::RingTempted { players, at_least } => {
                let who = self.player(players);
                format!("the Ring has tempted {who} {at_least} or more times this game")
            }
            Condition::TurnsBegun(players, comparison, n) => {
                self.turns_begun(players, comparison, n, true)
            }
            Condition::CompletedDungeon(players) => {
                self.completed_dungeon(players, "a dungeon", false)
            }
            Condition::CompletedDungeonNamed(players, name) => {
                self.completed_dungeon(players, name, false)
            }
            Condition::CastSpellOfColor(players, colors) => {
                self.cast_spell_of_color(players, colors, true)
            }
            Condition::CastSpellThisTurn(players, filter) => {
                self.cast_spell_this_turn(players, *filter, true)
            }
            Condition::AttackedWith(players, filter) => self.attacked_with(players, *filter, true),
            Condition::AttackedWithThisCombat(_, filter) => {
                self.attacked_this_combat(&[*filter], true)
            }
            Condition::DealtCombatDamageBy { players, sources } => {
                self.dealt_combat_damage_by(players, *sources, true)
            }
            Condition::DealtCombatDamageWith { players, sources } => {
                self.dealt_combat_damage_with(players, *sources, true)
            }
            Condition::EnteredThisTurnUnder {
                players,
                filter,
                another,
            } => self.entered_under(players, *filter, another, true),
            Condition::SacrificedThisTurn(players, filter) => {
                self.sacrificed_this_turn(players, *filter, true)
            }
            Condition::CreatureDiedThisTurn(filter) => self.creature_died(*filter, true),
            Condition::ShareCardType(objects) => self.share_card_type(objects, true),
            Condition::FirstCastThisTurn {
                filters,
                besides_this,
            } => self.first_cast(filters, besides_this, true),
            Condition::MeldPair(partner) => {
                let noun = self.noun(partner, Kind::Permanent);
                format!(
                    "you both own and control {} and {} named {}",
                    self.this,
                    noun.indefinite(Kind::Permanent),
                    self.meld.map_or("[its meld partner]", |(with, _)| with)
                )
            }
            Condition::AsCast(inner) => self.as_cast(*inner, true),
            Condition::Not(inner) => self.negated(*inner),
            Condition::All(conditions) => self.all_conditions(conditions),
            Condition::Any(conditions) => {
                let each: Vec<String> = conditions.iter().map(|&c| self.condition(c)).collect();
                // "Activate only if [this] or if you've sacrificed a Food this turn."
                if let [_, Condition::SacrificedThisTurn(..)] = conditions
                    && let [first, second] = each.as_slice()
                {
                    format!("{first} or if {second}")
                } else {
                    list(&each, "or")
                }
            }
        }
    }

    fn all_conditions(&mut self, conditions: &[Condition]) -> String {
        if let Some(clause) = self.same_graveyard(conditions) {
            return clause;
        }
        if let Some(clause) = self.both_cast(conditions) {
            return clause;
        }
        let each: Vec<String> = conditions.iter().map(|&c| self.condition(c)).collect();
        if let Some(rest) = each
            .iter()
            .map(|s| s.strip_prefix("you control "))
            .collect::<Option<Vec<_>>>()
            && rest.len() >= 2
        {
            let owned: Vec<String> = rest.into_iter().map(str::to_owned).collect();
            format!("you control {}", list(&owned, "and"))
        } else {
            list(&each, "and")
        }
    }

    /// What a condition about whether objects are somewhere is about: "it" for the object the
    /// ability is on, as the trigger has named it already ("When this Aura enters, if it's on
    /// the battlefield").
    fn condition_subject(&mut self, objects: Objects) -> String {
        match objects {
            Objects::This => "it".to_owned(),
            objects @ (Objects::Target(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::Tapped
            | Objects::Milled
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::RevealedBy(_)
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedYouControl
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_)) => self.objects(objects),
        }
    }

    /// "If it isn't a token", "if you lose the flip", "if you don't".
    #[allow(clippy::too_many_lines)] // One arm per condition, each a line or few.
    fn negated(&mut self, condition: Condition) -> String {
        match condition {
            Condition::AbilityNotUsedThisTurn => {
                "you have added mana with this ability this turn".to_owned()
            }
            Condition::Did | Condition::DidEach => "you don't".to_owned(),
            Condition::DealtDamageToPlayer => "no player is dealt damage this way".to_owned(),
            // "If you don't control a Ring-bearer": the negation of "you control a ...".
            Condition::Compare(Amount::Count(objects), Comparison::AtLeast, Amount::Fixed(1))
                if self.controls_one(*objects).is_some() =>
            {
                let controls = self.controls_one(*objects).unwrap_or_default();
                controls.replacen("you control", "you don't control", 1)
            }
            Condition::EchoDue => format!("it's not the case that {ECHO_DUE}"),
            Condition::TributeNotPaid => "tribute was paid".to_owned(),
            Condition::ItIs(crate::TimeOfDay::Neither) => "it's day or night".to_owned(),
            Condition::ItIs(time) => format!("it isn't {}", time_of_day(time)),
            Condition::Paid(kind) => self.paid_condition(kind, false),
            Condition::WasCastWith(objects, kind) => self.was_cast_with(objects, kind, false),
            Condition::SpentMana(cost) => {
                format!("{} wasn't spent to cast it", super::words::mana_text(cost))
            }
            Condition::Is(objects, filter) => self.is_not_condition(objects, filter),
            Condition::CardIs(objects, filter) => self.card_is(objects, filter, false),
            Condition::FirstCountersThisTurn(_) => {
                "it isn't the first time counters have been put on that creature this turn"
                    .to_owned()
            }
            Condition::PutCounterThisTurn(who, what, kind) => {
                self.put_counter(who, what, kind, false)
            }
            Condition::EnteredThisTurn(objects) => {
                format!("{} didn't enter this turn", self.objects(objects))
            }
            Condition::OnBattlefield(objects) => {
                let what = self.condition_subject(objects);
                format!(
                    "{} on the battlefield",
                    be(&what, self.is_plural(objects), false)
                )
            }
            Condition::Token(Objects::Those) => "it wasn't a token".to_owned(),
            Condition::Token(objects) => {
                let what = self.objects(objects);
                format!("{} a token", be(&what, false, false))
            }
            Condition::Cast(objects) => {
                format!("you didn't cast {}", self.condition_subject(objects))
            }
            Condition::CastFrom(objects, zone) => {
                let what = self.condition_subject(objects);
                format!("you didn't cast {what} from {}", cast_zone(zone))
            }
            Condition::EnteredOrCastFromYour(zone) => {
                let from = cast_zone(zone);
                format!("it didn't enter from {from} and you didn't cast it from {from}")
            }
            Condition::YouDiscarded(objects) => {
                format!(
                    "you didn't discard {} this turn",
                    self.condition_subject(objects)
                )
            }
            Condition::Monstrous(objects) => self.designated(objects, "monstrous", false),
            Condition::Renowned(objects) => self.designated(objects, "renowned", false),
            Condition::Paired(objects) => self.paired(objects, false),
            Condition::WasControlledBy(objects, players) => {
                self.was_controlled(objects, players, false)
            }
            Condition::AnyWasControlledBy(objects, players) => {
                self.any_was_controlled(objects, players, false)
            }
            Condition::WonFlip => "you lose the flip".to_owned(),
            Condition::WonClash => "you lose".to_owned(),
            Condition::BentAll(players) => self.done_all_four(players, false),
            Condition::FaceDownPlay(players) => self.face_down_play(players, false),
            Condition::DrewInDrawStep(players) => format!(
                "{} didn't draw a card in their draw step this turn",
                self.player(players)
            ),
            Condition::TurnOf(players) => format!("it isn't {} turn", self.possessive(players)),
            Condition::BeenAttackedThisStep(players) => self.been_attacked(players, true),
            Condition::During { turn, point } => format!("it isn't {}", self.during(turn, point)),
            Condition::FirstOfTurn(step) => format!("it isn't {}", first_of_turn(step)),
            Condition::StartingPlayer(players) => {
                format!(
                    "{} the starting player",
                    starting(&self.player(players), false)
                )
            }
            Condition::Holds(players, designation) => {
                let you = players == Players::You;
                holding(&self.player(players), designation, you, false)
            }
            Condition::RingTempted { players, at_least } => {
                let who = self.player(players);
                format!("the Ring hasn't tempted {who} {at_least} or more times this game")
            }
            Condition::TurnsBegun(players, comparison, n) => {
                self.turns_begun(players, comparison, n, false)
            }
            Condition::CompletedDungeon(players) => {
                self.completed_dungeon(players, "a dungeon", true)
            }
            Condition::CompletedDungeonNamed(players, name) => {
                self.completed_dungeon(players, name, true)
            }
            Condition::CastSpellOfColor(players, colors) => {
                self.cast_spell_of_color(players, colors, false)
            }
            Condition::CastSpellThisTurn(players, filter) => {
                self.cast_spell_this_turn(players, *filter, false)
            }
            Condition::AttackedWith(players, filter) => self.attacked_with(players, *filter, false),
            Condition::AttackedWithThisCombat(_, filter) => {
                self.attacked_this_combat(&[*filter], false)
            }
            Condition::DealtCombatDamageBy { players, sources } => {
                self.dealt_combat_damage_by(players, *sources, false)
            }
            Condition::DealtCombatDamageWith { players, sources } => {
                self.dealt_combat_damage_with(players, *sources, false)
            }
            Condition::EnteredThisTurnUnder {
                players,
                filter,
                another,
            } => self.entered_under(players, *filter, another, false),
            Condition::SacrificedThisTurn(players, filter) => {
                self.sacrificed_this_turn(players, *filter, false)
            }
            Condition::CreatureDiedThisTurn(filter) => self.creature_died(*filter, false),
            Condition::ShareCardType(objects) => self.share_card_type(objects, false),
            Condition::FirstCastThisTurn {
                filters,
                besides_this,
            } => self.first_cast(filters, besides_this, false),
            Condition::AsCast(inner) => self.as_cast(*inner, false),
            Condition::Not(inner) => self.condition(*inner),
            Condition::Compare(left, comparison, right)
                if let Some(inverted) = invert_comparison(comparison)
                    && let Some(text) = self.tally_condition(left, inverted, right) =>
            {
                text
            }
            Condition::HasChosenName(Objects::Those) if self.done_this_way.is_some() => {
                format!(
                    "no card with the chosen name was {} this way",
                    self.done_this_way.unwrap_or_default()
                )
            }
            Condition::Compare(..)
            | Condition::HasChosenName(_)
            | Condition::All(_)
            | Condition::Any(_)
            | Condition::MeldPair(_) => {
                format!("it's not true that {}", self.condition(condition))
            }
        }
    }

    /// One amount held against another, in the words a card uses for the common shapes.
    #[allow(
        clippy::too_many_lines,
        reason = "one template per shape of comparison"
    )]
    fn compare(&mut self, left: Amount, comparison: Comparison, right: Amount) -> String {
        if let (Amount::TimesResolvedThisTurn, Comparison::Equal, Amount::Fixed(n)) =
            (left, comparison, right)
        {
            let nth = super::words::ordinal(n);
            return format!("this is the {nth} time this ability has resolved this turn");
        }
        if comparison == Comparison::Prime {
            return self.prime(left);
        }
        if let Some(said) = self.compare_this_way(left, comparison, right) {
            return said;
        }
        // "If none of them were cast or no mana was spent to cast them".
        if let (Amount::ManaSpentOnEntrants, Comparison::Equal, Amount::Fixed(0)) =
            (left, comparison, right)
        {
            return "none of them were cast or no mana was spent to cast them".to_owned();
        }
        // Unravel's "if the amount of mana spent to cast that spell was less than its mana
        // value".
        if let (Amount::ManaSpent(spent), Comparison::LessThan, Amount::ManaValue(value)) =
            (left, comparison, right)
            && spent == value
        {
            let subject = if let Objects::Target(_) = spent {
                "that spell".to_owned()
            } else {
                self.condition_subject(spent)
            };
            return format!(
                "the amount of mana spent to cast {subject} was less than its mana value"
            );
        }
        // "That opponent's speed is greater than each other player's speed".
        if let (
            Amount::Speed(player),
            Comparison::MoreThan,
            Amount::Most(Players::EachOther(other), &Amount::Speed(Players::You)),
        ) = (left, comparison, right)
            && *other == player
        {
            let whose = self.speed_owner(player);
            return format!("{whose} speed is greater than each other player's speed");
        }
        if let Some(phrase) = self.compared_in_their_words(left, comparison, right) {
            return phrase;
        }
        // "An opponent controls more lands than you": the most any of them has against
        // yours.
        if let Amount::Most(players, inner) = left
            && *inner == right
            && let Some((verb, noun)) = self.holding(right)
        {
            let who = match players {
                Players::EachOpponent => "an opponent".to_owned(),
                Players::EachPlayer => "a player".to_owned(),
                other @ (Players::You
                | Players::Target(_)
                | Players::ControllerOf(_)
                | Players::OwnerOf(_)
                | Players::Enchanted
                | Players::DefendingPlayer
                | Players::GiftRecipient
                | Players::Chosen
                | Players::MostLife
                | Players::ThatPlayer
                | Players::SubgameNonwinners
                | Players::Unable
                | Players::Unpaid
                | Players::DealtCombatDamageByThisThisTurn
                | Players::OpponentsWhoAttackedYou
                | Players::EachOther(_)) => self.player(other),
            };
            let than = match comparison {
                Comparison::MoreThan | Comparison::AtLeast => "more",
                Comparison::LessThan | Comparison::AtMost => "fewer",
                Comparison::Equal => "as many",
                Comparison::Prime => unreachable!("worded above"),
            };
            let word = if comparison == Comparison::Equal {
                "as"
            } else {
                "than"
            };
            let verb = if verb == "have" { "has" } else { "controls" };
            return format!("{who} {verb} {than} {noun} {word} you");
        }
        if let Amount::Fixed(n) = right
            && let Some(phrase) = self.compare_fixed(left, comparison, n)
        {
            return phrase;
        }
        if let Some(phrase) = self.many_counters(left, comparison, right) {
            return phrase;
        }
        let left = self.amount(left);
        let right = self.amount(right);
        let relation = match comparison {
            Comparison::AtLeast => "at least",
            Comparison::AtMost => "at most",
            Comparison::Equal => "equal to",
            Comparison::MoreThan => "greater than",
            Comparison::LessThan => "less than",
            Comparison::Prime => unreachable!("worded above"),
        };
        format!("{left} is {relation} {right}")
    }

    /// "You control a prime number of lands": the right amount says nothing.
    fn prime(&mut self, left: Amount) -> String {
        match self.holding(left) {
            Some((verb, noun)) => format!("you {verb} a prime number of {noun}"),
            None => format!("{} is a prime number", self.amount(left)),
        }
    }

    /// Common phrasings when comparing an amount against a fixed number.
    #[allow(clippy::too_many_lines)]
    fn compare_fixed(&mut self, left: Amount, comparison: Comparison, n: u8) -> Option<String> {
        let many = how_many(comparison, n);
        match left {
            // "The number of other Caves you control plus ... is three or greater".
            Amount::Sum(..) if comparison == Comparison::AtLeast => {
                let sum = self.amount(left);
                Some(format!("{sum} is {} or greater", super::words::number(n)))
            }
            // "If seven or more {E} was paid this way".
            Amount::CountersPaid => Some(format!("{many} {{E}} was paid this way")),
            // "Max speed" is speed 4 ([CR 702.179e]).
            //
            // [CR 702.179e]: https://yawgatog.com/resources/magic-rules/#R702179e
            Amount::Speed(players) if comparison == Comparison::AtLeast && n == 4 => {
                let who = self.player(players);
                let have = if players == Players::You {
                    "have"
                } else {
                    "has"
                };
                Some(format!("{who} {have} max speed"))
            }
            Amount::Counters(objects, kind) => {
                Some(self.counter_condition(objects, kind, comparison, n))
            }
            Amount::AllCounters(objects) => {
                Some(self.any_counter_condition(*objects, comparison, n))
            }
            // "If X is 6 or more", "while its power is 4 or greater".
            Amount::X if comparison == Comparison::AtLeast => Some(format!("X is {n} or more")),
            // Of several creatures, what they have together.
            Amount::Power(objects) | Amount::Toughness(objects)
                if comparison == Comparison::AtLeast && matches!(objects, Objects::All { .. }) =>
            {
                Some(self.total_at_least(left, objects, n))
            }
            // "If its power is exactly 20".
            Amount::Power(_) | Amount::Toughness(_) if comparison == Comparison::Equal => {
                Some(format!("{} is exactly {n}", self.amount(left)))
            }
            Amount::Power(_) | Amount::Toughness(_) if comparison == Comparison::AtLeast => {
                Some(format!("{} is {n} or greater", self.amount(left)))
            }
            // "If Hellkite Hatchling devoured a creature" (see CR 702.82b).
            Amount::Devoured(objects) if n == 1 && comparison == Comparison::AtLeast => {
                Some(format!("{} devoured a creature", self.objects(objects)))
            }
            Amount::Count(objects)
                if n == 1
                    && comparison == Comparison::AtLeast
                    && let Some(said) = self.one_is_exiled_with_this(*objects) =>
            {
                Some(said)
            }
            // "If two or more of those creatures are attacking you and/or planeswalkers you
            // control": of the attackers a declaration's trigger carries.
            Amount::Count(Objects::Matching(
                Objects::Carried,
                Filter::AttackingYouOrYourPlaneswalkers,
            )) if self.carries_attackers() => {
                let are = if n == 1 { "is" } else { "are" };
                Some(format!(
                    "{many} of those creatures {are} attacking you and/or planeswalkers you control"
                ))
            }
            Amount::Count(objects) => {
                if let Some((players, zone)) = whole_zone(*objects)
                    && n <= 1
                    && how_many(comparison, n) == "no"
                {
                    if players == Players::You && zone == Zone::Hand {
                        return Some("you have no cards in hand".to_owned());
                    }
                    let owner = self.possessive(players);
                    return Some(format!("{owner} {} has no cards in it", zone_name(zone)));
                }
                if n == 1
                    && comparison == Comparison::AtLeast
                    && let Some(phrase) = self.controls_one(*objects)
                {
                    return Some(phrase);
                }
                if !matches!(
                    objects,
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        ..
                    }
                ) && let Some((verb, noun)) = self.holding(left)
                {
                    return Some(format!("you {verb} {many} {noun}"));
                }
                // "There's a Lesson card in your graveyard".
                if n == 1
                    && comparison == Comparison::AtLeast
                    && matches!(
                        objects,
                        Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            ..
                        }
                    )
                {
                    let thing = with_article(&self.one_of_counted(*objects));
                    return Some(format!("there's {thing}"));
                }
                if let Objects::InZoneOf {
                    zone: Zone::Hand,
                    players: Players::ThatPlayer,
                    filter: Filter::Any,
                } = *objects
                {
                    let cards = if n == 1 && comparison == Comparison::Equal {
                        "card"
                    } else {
                        "cards"
                    };
                    return Some(format!("that player has {many} {cards} in hand"));
                }
                let things = self.tallied(*objects);
                Some(format!("there are {many} {things}"))
            }
            // "There are five colors among permanents you control": five is every color
            // (CR 105.1), so "at least five" goes unsaid.
            Amount::Distinct(Quality::Color, objects)
                if n == 5 && comparison == Comparison::AtLeast =>
            {
                let among = self.counted_objects(*objects);
                Some(format!("there are five colors among {among}"))
            }
            // "There are three or more different kinds of counters among creatures you control".
            Amount::Distinct(Quality::CounterKind, objects) => {
                let among = self.counted_objects(*objects);
                Some(format!(
                    "there are {many} different kinds of counters among {among}"
                ))
            }
            // "There are four or more card types among cards exiled with this creature".
            Amount::Distinct(crate::effect::Quality::CardType, &Objects::ExiledWithThis) => {
                Some(format!(
                    "there are {many} card types among cards exiled with {}",
                    self.objects(Objects::This)
                ))
            }
            // Coven: "you control three or more creatures with different powers", and Field of
            // the Dead's "seven or more lands with different names".
            Amount::Distinct(
                quality @ (crate::Quality::CardType | crate::Quality::PermanentType),
                objects,
            ) => {
                let among = self.counted_objects(*objects);
                let types = quality.singular();
                Some(format!("there are {many} {types}s among {among}"))
            }
            Amount::Distinct(quality, objects) => {
                let different = super::references::with_different(quality)?;
                let (verb, noun) = self.holding(Amount::Count(objects))?;
                Some(format!(
                    "you {verb} {many} {noun} with different {different}"
                ))
            }
            // A life total is printed in figures: "5 or less life".
            Amount::Life(Players::You) if comparison == Comparison::AtMost && n > 0 => {
                Some(format!("you have {n} or less life"))
            }
            Amount::Life(Players::You) => Some(format!("you have {many} life")),
            // "As long as you have six or more unspent mana".
            Amount::UnspentMana(Players::You) => Some(format!("you have {many} unspent mana")),
            // "If the creature the opponent controls is dealt excess damage this way", after
            // which "that much" is that damage.
            Amount::ExcessDamage(objects) if n == 1 && comparison == Comparison::AtLeast => {
                Some(self.dealt_excess_damage(objects))
            }
            Amount::Fewest(players, inner) => fewest::fewest_has(players, *inner, comparison, n),
            // "If no mana was spent to cast it", as Lavinia, Azorius Renegade says, and "if
            // at least four mana was spent to cast it", as Sahagin says.
            Amount::ManaSpent(objects)
                if comparison == Comparison::AtLeast
                    || (n == 0 && matches!(comparison, Comparison::Equal | Comparison::AtMost)) =>
            {
                let subject = if matches!(objects, Objects::This | Objects::TriggeredOn) {
                    "it".to_owned()
                } else {
                    self.condition_subject(objects)
                };
                let much = match comparison {
                    Comparison::AtLeast => format!("at least {}", super::words::number(n)),
                    Comparison::AtMost
                    | Comparison::Equal
                    | Comparison::MoreThan
                    | Comparison::LessThan
                    | Comparison::Prime => "no".to_owned(),
                };
                Some(format!("{much} mana was spent to cast {subject}"))
            }
            Amount::Fixed(_)
            | Amount::X
            | Amount::ThatMany
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::Sum(..)
            | Amount::Greatest(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::Blockers { .. }
            | Amount::Divided { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::ManaValue(_)
            | Amount::ColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::AtMost(..)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::ManaSpent(_)
            | Amount::ManaSpentFrom { .. }
            | Amount::Life(_)
            | Amount::PlayerCounters(..)
            | Amount::Most(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::StartingLife(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::ModesChosen
            | Amount::TimesReplicated
            | Amount::TimesKicked
            | Amount::CrewersThisTurn
            | Amount::ColorsSpent
            | Amount::ManaSpentOnEntrants => None,
        }
    }
}

/// The part of a target's filter that names what kind of object it is, for "that artifact":
/// its card types, without "with mana value X or less" or who controls it.
pub(super) fn kind_of(filter: Filter) -> Filter {
    filter.conjunction().map_or(filter, |parts| {
        parts
            .iter()
            .copied()
            .find(|part| matches!(part, Filter::Types(_)))
            .unwrap_or(Filter::Any)
    })
}
