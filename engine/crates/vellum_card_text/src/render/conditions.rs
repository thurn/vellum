//! Templates for conditions, including the phrases that compare two amounts.

use super::Ctx;
use super::filters::{Kind, zone_name};
use super::words::{be, how_many, list, number, starting};
use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::render::abilities::BURIED;
use crate::{TurnPhase, TurnPoint};
use designations::holding;
pub(super) use designations::{taking, time_of_day};
use turn_history::cast_zone;

/// Echo's intervening "if" (CR 702.30a).
const ECHO_DUE: &str =
    "this permanent came under your control since the beginning of your last upkeep";

mod activation;
mod all;
pub(in crate::render) mod controls;
mod counters;
mod designations;
mod fewest;
mod fixed;
mod has;
mod in_each_zone;
mod is;
mod kind;
mod moved;
mod opponents;
mod players_who;
mod tally;
mod this_way;
mod turn_history;
mod turns;
mod whole_zone;
mod without_you;
pub(super) use kind::kind_of;
use moved::cast_from_outside_the_hand;
use turns::{first_of_turn, invert_comparison};
use whole_zone::in_a_single_graveyard;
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
        if let Some(text) =
            (self.another_than_those_and_this(condition)).or_else(|| Self::owns_in_exile(condition))
        {
            return text;
        }
        // "If this card is in your graveyard": the card is there, not a count of it.
        if condition == BURIED {
            return format!("{} is in your graveyard", self.this);
        }
        if condition == Condition::EMINENT {
            return format!("{} is in the command zone or on the battlefield", self.this);
        }
        match condition {
            Condition::AbilityNotUsedThisTurn => {
                "you haven't added mana with this ability this turn".to_owned()
            }
            Condition::Did
                if self
                    .wording
                    .is_some_and(|wording| wording.asks_if_you_pay()) =>
            {
                "you pay".to_owned()
            }
            Condition::Did | Condition::DidEach => "you do".to_owned(),
            Condition::DealtDamageToPlayer => "a player is dealt damage this way".to_owned(),
            Condition::PowerBecameThisWay(n) => format!("its power becomes {n} this way"),
            Condition::EchoDue => ECHO_DUE.to_owned(),
            Condition::HasAnotherActivatedAbility => {
                format!("{} has another activated ability", self.this)
            }
            Condition::TributeNotPaid => "tribute wasn't paid".to_owned(),
            Condition::ChoseOtherRingBearer => self.chose_other_ring_bearer(true),
            Condition::ItIs(time) => format!("it's {}", time_of_day(time)),
            Condition::Paid(kind) => self.paid_condition(kind, true),
            Condition::WasCastWith(objects, kind) => self.was_cast_with(objects, kind, true),
            // A spell is named: "if {W} was spent to cast this spell".
            Condition::SpentMana(cost) if let Some(color) = adamant_color(cost) => {
                let this = &self.this;
                format!("at least three {color} mana was spent to cast {this}")
            }
            Condition::SpentMana(cost) if cost == crate::mana("{R}{R}{R}{R}{R}{R}{R}") => {
                "at least seven red mana was spent to cast this spell".to_owned()
            }
            Condition::SpentMana(cost) => {
                let object = if self.is_a_spell() { &self.this } else { "it" };
                format!(
                    "{} was spent to cast {object}",
                    super::words::mana_text(cost)
                )
            }
            Condition::ActivationSpentFrom(from) => format!(
                "mana from {} was spent to activate this ability",
                super::words::with_article(from.name())
            ),
            Condition::SpentSnowMana => "{S} was spent to cast this spell".to_owned(),
            Condition::SpentSnowManaOfSpellsColor => {
                "{S} of any of that spell's colors was spent to cast it".to_owned()
            }
            Condition::ActivationCostHasX => format!("{} contains {{X}}", self.triggering_costs()),
            Condition::RemovedLoyaltyAtLeast(n) => counters::removed_loyalty(n, true),
            Condition::UnattachedFrom(filter) => self.unattached_from(*filter, "was"),
            Condition::CameUnderControlThisTurn => self.came_under_control(true),
            Condition::ExploitedByThis => "it exploited that creature".to_owned(),
            Condition::Compare(Amount::ActivationColorsSpent, comparison, right) => {
                self.activation_colors(comparison, right)
            }
            Condition::Compare(
                Amount::Power(objects),
                Comparison::AtMost,
                Amount::Least(stat @ crate::Stat::Power, among),
            ) => self.has_the_least(objects, stat, *among),
            Condition::Compare(left, comparison, right) => {
                Self::a_players_life(left, comparison, right)
                    .or_else(|| self.one_is_attacking(left, comparison, right))
                    .or_else(|| self.any_attacker_has(left, comparison, right))
                    .unwrap_or_else(|| self.compare(left, comparison, right))
            }
            Condition::Is(objects, Filter::AttackedThisTurn) => {
                format!("{} attacked this turn", self.objects(objects))
            }
            Condition::Is(objects, Filter::BlockedThisTurn) => {
                format!("{} blocked this turn", self.objects(objects))
            }
            Condition::Is(objects, Filter::AttackedOrBlockedSinceYourLastUpkeep) => {
                format!(
                    "{} attacked or blocked since your last upkeep",
                    self.objects(objects)
                )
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
            Condition::Is(Objects::This, Filter::AttackingPlayer(players)) => {
                format!("it's attacking {}", super::filters::attacked(*players))
            }
            Condition::Is(objects, filter) => self.is_condition(objects, filter),
            Condition::CardIs(objects, filter) => self.card_is(objects, filter, true),
            Condition::FirstCountersThisTurn(_)
            | Condition::FirstTimeTappedThisTurn(_)
            | Condition::FirstCountersOfKindThisTurn(..) => self.first_time(condition, "it's"),
            Condition::PutCounterThisTurn(who, what, kind) => {
                self.put_counter(who, what, kind, true)
            }
            Condition::ReceivedCounterThisTurn(what) => self.received_counter(what, true),
            Condition::EnteredThisTurn(objects) => {
                format!("{} entered this turn", self.objects(objects))
            }
            // An activated ability can open with this condition before it has named its source.
            Condition::OnBattlefield(Objects::This)
                if self.trigger.is_none() && !self.this_named.get() =>
            {
                format!("{} is on the battlefield", self.objects(Objects::This))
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
            Condition::CastFrom(Objects::This, Zone::Hand) if self.is_a_spell() => {
                "this spell was cast from your hand".to_owned()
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
            Condition::AttackingBattle(objects) => {
                self.designated(objects, "attacking a battle", true)
            }
            Condition::AttackingAlone(objects) => self.designated(objects, "attacking alone", true),
            Condition::AttackedOrBlockedThisCombat(objects) => {
                self.combat_declaration(objects, true)
            }
            Condition::AttackedAlongside(what, n) => self.attacked_alongside(what, n, true),
            Condition::AttackedBattleThisTurn(objects) => self.attacked_battle(objects, true),
            Condition::DealtCombatDamageToCreatureThisTurn(objects) => {
                self.damaged_a_creature(objects, true)
            }
            Condition::ColoredManaSymbolsAtLeast(objects, least) => {
                self.colored_symbols(objects, least, true)
            }
            Condition::HasSingleTarget(objects) => self.single_target(objects, true),
            Condition::Paired(objects) => self.paired(objects, true),
            Condition::PairedWithSoulbond(objects) => self.paired_with_soulbond(objects, true),
            Condition::WasControlledBy(o, p) => self.was_controlled(o, p, true),
            Condition::AnyWasControlledBy(o, p) => self.any_was_controlled(o, p, true),
            Condition::ExiledMatching(filter) => self.exiled_matching(filter, true),
            Condition::WonFlip => "you win the flip".to_owned(),
            Condition::WonClash => self.won_clash(true),
            Condition::CycledThisNameAtLeast(n) => self.cycled_this_name(n, true),
            Condition::CastAnotherOfThisName => self.cast_another_of_this_name(true),
            Condition::CastAnother(filter) => self.cast_another(filter, true),
            Condition::RolledAtLeast(n) => format!("any of those results was {n} or higher"),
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
            Condition::DrewInDrawStep(_)
            | Condition::HadNoCardsInHandAtTurnStart(_)
            | Condition::PlayerCastSameNameThisTurn(..) => self.noted_this_turn(condition, true),
            Condition::TurnOf(players) => format!("it's {} turn", self.possessive(players)),
            Condition::PlayedLandThisTurn => "you played a land this turn".to_owned(),
            Condition::IsExtraTurn => "it's an extra turn".to_owned(),
            Condition::BeenAttackedThisStep(players) => self.been_attacked(players, false),
            Condition::AttackedYouLastTurn(_)
            | Condition::AttackedYouThisCombat(_)
            | Condition::HigherLifeThanAnotherOpponent(_) => self.of_opponents(condition, true),
            Condition::AttackedPlayerThisTurn { attacker, defender } => {
                self.attacked_player(attacker, defender, true)
            }
            Condition::During {
                turn: Some(players),
                point: TurnPoint::Phase(TurnPhase::Main),
            } => format!("it's {} main phase", self.possessive(players)),
            Condition::During {
                turn,
                point: TurnPoint::Phase(TurnPhase::Combat),
            } => format!("it's {}", self.combat_phase(turn)),
            Condition::During { turn, point } => format!("it's {}", self.during(turn, point)),
            Condition::FirstOfTurn(step) => format!("it's {}", first_of_turn(step)),
            Condition::StartingPlayer(players) => {
                format!(
                    "{} the starting player",
                    starting(&self.player(players), true)
                )
            }
            Condition::IsPlayer(who, among) => self.is_player(who, among, true),
            Condition::Holds(players, designation) => {
                let you = players == Players::You;
                holding(&self.player(players), designation, you, true)
            }
            Condition::RingTempted { players, at_least } => {
                let who = self.player(players);
                format!("the Ring has tempted {who} {at_least} or more times this game")
            }
            Condition::TurnsBegun(..) | Condition::BegunExtraTurnThisGame(_) => {
                self.turns_taken(condition, true)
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
            Condition::AttackedWithAtLeast(..) | Condition::PutCounterOnThisTurn(..) => {
                self.done_this_turn(condition, true)
            }
            Condition::AttackedWithThis(players) => self.attacked_with_this(players, true),
            Condition::AttackedWithTotalPower(who, n) => self.attacked_with_power(who, n, true),
            Condition::DealtCombatDamageBy { .. }
            | Condition::DealtCombatDamageWith { .. }
            | Condition::DealtCombatDamageByThis(_)
            | Condition::DealtCombatDamageWithTypeOfThis
            | Condition::CrewedThisTurnBy(_) => self.done_by_a_creature(condition, true),
            Condition::EnteredThisTurnUnder {
                players,
                filter,
                another,
            } => self.entered_under(players, *filter, another, true),
            Condition::EnteredLastTurnUnder {
                players,
                filter,
                another,
            } => self.had_enter_last_turn(players, *filter, another, true),
            Condition::SacrificedThisTurn(players, filter) => {
                self.sacrificed_this_turn(players, *filter, true)
            }
            Condition::DealtExcessDamage(players) => self.dealt_excess_this_turn(players, true),
            Condition::ActivatedAtLeastThisTurn(n) => format!(
                "this ability has been activated {} or more times this turn",
                number(n)
            ),
            Condition::ShareNameAtLeast { among, count } => {
                let group = self.compare(
                    Amount::Count(among),
                    Comparison::AtLeast,
                    Amount::Fixed(count),
                );
                format!("{group} with the same name as one another")
            }
            Condition::ShareCardType(_)
            | Condition::AllShareCardType(_)
            | Condition::ShareColor(_) => self.sharing(condition, true),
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
                if let Some(said) = in_a_single_graveyard(conditions) {
                    return said;
                }
                if let Some(said) = self.controlled_or_token_destroyed(conditions) {
                    return said;
                }
                if let Some(said) = self.revealed_or_controlled(conditions) {
                    return said;
                }
                if let Some(said) = self.dealt_by_this_or(conditions) {
                    return said;
                }
                let each: Vec<String> = conditions.iter().map(|&c| self.condition(c)).collect();
                if let Some(said) = tally::scried_or_surveilled(conditions, &each) {
                    return said;
                }
                // "Activate only if [this] or if you've sacrificed a Food this turn."
                // "Activate only if this land entered this turn or if you control a basic land."
                if let [_, Condition::SacrificedThisTurn(..)]
                | [Condition::EnteredThisTurn(Objects::This), _] = conditions
                    && let [first, second] = each.as_slice()
                {
                    format!("{first} or if {second}")
                } else {
                    list(&each, "or")
                }
            }
        }
    }

    /// What a condition about whether objects are somewhere is about: "it" for the object the
    /// ability is on, as the trigger has named it already ("When this Aura enters, if it's on
    /// the battlefield").
    fn condition_subject(&mut self, objects: Objects) -> String {
        match objects {
            Objects::This => self.naming(objects, "it".to_owned()),
            objects @ (Objects::Target(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::ExiledThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::AttachedToOf(_)
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::AllButLibraryBottom { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedPart(_)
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
            Condition::PowerBecameThisWay(n) => format!("its power doesn't become {n} this way"),
            // "If you don't control a Ring-bearer": the negation of "you control a ...".
            Condition::Compare(Amount::Count(objects), Comparison::AtLeast, Amount::Fixed(1))
                if self.controls_one(*objects).is_some() =>
            {
                let controls = self.controls_one(*objects).unwrap_or_default();
                controls.replacen("you control", "you don't control", 1)
            }
            Condition::EchoDue => format!("it's not the case that {ECHO_DUE}"),
            Condition::HasAnotherActivatedAbility => {
                format!("{} has no other activated abilities", self.this)
            }
            Condition::TributeNotPaid => "tribute was paid".to_owned(),
            Condition::ChoseOtherRingBearer => self.chose_other_ring_bearer(false),
            Condition::ItIs(crate::TimeOfDay::Neither) => "it's day or night".to_owned(),
            Condition::ItIs(time) => format!("it isn't {}", time_of_day(time)),
            Condition::Paid(kind) => self.paid_condition(kind, false),
            Condition::WasCastWith(objects, kind) => self.was_cast_with(objects, kind, false),
            Condition::SpentMana(cost) => {
                format!("{} wasn't spent to cast it", super::words::mana_text(cost))
            }
            Condition::ActivationSpentFrom(from) => format!(
                "no mana from {} was spent to activate this ability",
                super::words::with_article(from.name())
            ),
            Condition::SpentSnowMana => "{S} wasn't spent to cast this spell".to_owned(),
            Condition::SpentSnowManaOfSpellsColor => {
                "{S} of any of that spell's colors wasn't spent to cast it".to_owned()
            }
            Condition::UnattachedFrom(filter) => self.unattached_from(*filter, "wasn't"),
            Condition::RemovedLoyaltyAtLeast(n) => counters::removed_loyalty(n, false),
            Condition::ActivationCostHasX => {
                format!("{} doesn't contain {{X}}", self.triggering_costs())
            }
            Condition::CameUnderControlThisTurn => self.came_under_control(false),
            Condition::ExploitedByThis => "it didn't exploit that creature".to_owned(),
            Condition::Is(objects, filter) => self.is_not_condition(objects, filter),
            Condition::CardIs(objects, filter) => self.card_is(objects, filter, false),
            Condition::FirstCountersThisTurn(_)
            | Condition::FirstTimeTappedThisTurn(_)
            | Condition::FirstCountersOfKindThisTurn(..) => self.first_time(condition, "it isn't"),
            Condition::PutCounterThisTurn(who, what, kind) => {
                self.put_counter(who, what, kind, false)
            }
            Condition::ReceivedCounterThisTurn(what) => self.received_counter(what, false),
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
            Condition::AttackingBattle(objects) => {
                self.designated(objects, "attacking a battle", false)
            }
            Condition::AttackingAlone(objects) => {
                self.designated(objects, "attacking alone", false)
            }
            Condition::AttackedOrBlockedThisCombat(objects) => {
                self.combat_declaration(objects, false)
            }
            Condition::AttackedAlongside(what, n) => self.attacked_alongside(what, n, false),
            Condition::AttackedBattleThisTurn(objects) => self.attacked_battle(objects, false),
            Condition::DealtCombatDamageToCreatureThisTurn(objects) => {
                self.damaged_a_creature(objects, false)
            }
            Condition::ColoredManaSymbolsAtLeast(objects, least) => {
                self.colored_symbols(objects, least, false)
            }
            Condition::HasSingleTarget(objects) => self.single_target(objects, false),
            Condition::Paired(objects) => self.paired(objects, false),
            Condition::PairedWithSoulbond(objects) => self.paired_with_soulbond(objects, false),
            Condition::WasControlledBy(objects, players) => {
                self.was_controlled(objects, players, false)
            }
            Condition::AnyWasControlledBy(objects, players) => {
                self.any_was_controlled(objects, players, false)
            }
            Condition::ExiledMatching(filter) => self.exiled_matching(filter, false),
            Condition::WonFlip => "you lose the flip".to_owned(),
            Condition::WonClash => self.won_clash(false),
            Condition::CycledThisNameAtLeast(n) => self.cycled_this_name(n, false),
            Condition::CastAnotherOfThisName => self.cast_another_of_this_name(false),
            Condition::CastAnother(filter) => self.cast_another(filter, false),
            Condition::RolledAtLeast(n) => format!("none of those results was {n} or higher"),
            Condition::BentAll(players) => self.done_all_four(players, false),
            Condition::FaceDownPlay(players) => self.face_down_play(players, false),
            Condition::DrewInDrawStep(_)
            | Condition::HadNoCardsInHandAtTurnStart(_)
            | Condition::PlayerCastSameNameThisTurn(..) => self.noted_this_turn(condition, false),
            Condition::TurnOf(players) => format!("it isn't {} turn", self.possessive(players)),
            Condition::PlayedLandThisTurn => "you didn't play a land this turn".to_owned(),
            Condition::IsExtraTurn => "it isn't an extra turn".to_owned(),
            Condition::BeenAttackedThisStep(players) => self.been_attacked(players, true),
            Condition::AttackedYouLastTurn(_)
            | Condition::AttackedYouThisCombat(_)
            | Condition::HigherLifeThanAnotherOpponent(_) => self.of_opponents(condition, false),
            Condition::AttackedPlayerThisTurn { attacker, defender } => {
                self.attacked_player(attacker, defender, false)
            }
            Condition::During { turn, point } => format!("it isn't {}", self.during(turn, point)),
            Condition::FirstOfTurn(step) => format!("it isn't {}", first_of_turn(step)),
            Condition::StartingPlayer(players) => {
                format!(
                    "{} the starting player",
                    starting(&self.player(players), false)
                )
            }
            Condition::IsPlayer(who, among) => self.is_player(who, among, false),
            Condition::Holds(players, designation) => {
                let you = players == Players::You;
                holding(&self.player(players), designation, you, false)
            }
            Condition::RingTempted { players, at_least } => {
                let who = self.player(players);
                format!("the Ring hasn't tempted {who} {at_least} or more times this game")
            }
            Condition::TurnsBegun(..) | Condition::BegunExtraTurnThisGame(_) => {
                self.turns_taken(condition, false)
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
            Condition::AttackedWithAtLeast(..) | Condition::PutCounterOnThisTurn(..) => {
                self.done_this_turn(condition, false)
            }
            Condition::AttackedWithThis(players) => self.attacked_with_this(players, false),
            Condition::AttackedWithTotalPower(who, n) => self.attacked_with_power(who, n, false),
            Condition::DealtCombatDamageBy { .. }
            | Condition::DealtCombatDamageWith { .. }
            | Condition::DealtCombatDamageByThis(_)
            | Condition::DealtCombatDamageWithTypeOfThis
            | Condition::CrewedThisTurnBy(_) => self.done_by_a_creature(condition, false),
            Condition::EnteredThisTurnUnder {
                players,
                filter,
                another,
            } => self.entered_under(players, *filter, another, false),
            Condition::EnteredLastTurnUnder {
                players,
                filter,
                another,
            } => self.had_enter_last_turn(players, *filter, another, false),
            Condition::SacrificedThisTurn(players, filter) => {
                self.sacrificed_this_turn(players, *filter, false)
            }
            Condition::DealtExcessDamage(players) => self.dealt_excess_this_turn(players, false),
            Condition::ActivatedAtLeastThisTurn(n) => format!(
                "this ability has been activated fewer than {} times this turn",
                number(n)
            ),
            Condition::ShareCardType(_)
            | Condition::AllShareCardType(_)
            | Condition::ShareColor(_) => self.sharing(condition, false),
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
                self.negated_chosen_name()
            }
            Condition::Any(items) => self.negated_any(condition, items),
            Condition::ShareNameAtLeast { .. }
            | Condition::Compare(..)
            | Condition::HasChosenName(_)
            | Condition::All(_)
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
        // "If mana from a Treasure was spent to cast it".
        if matches!(left, Amount::ManaSpentFrom { .. })
            && matches!(
                (comparison, right),
                (Comparison::MoreThan, Amount::Fixed(0)) | (Comparison::AtLeast, Amount::Fixed(1))
            )
        {
            let amount = self.amount(left);
            if let Some(mana) = amount.strip_prefix("the amount of ") {
                return mana.replacen(" spent to cast ", " was spent to cast ", 1);
            }
        }
        // "If none of them were cast or no mana was spent to cast them".
        if let (Amount::ManaSpentOnEntrants, Comparison::Equal, Amount::Fixed(0)) =
            (left, comparison, right)
        {
            return "none of them were cast or no mana was spent to cast them".to_owned();
        }
        // "If the amount of mana spent to cast that spell was less than its mana value".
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
        if let Some(phrase) = self.against_each_opponent(left, comparison, right) {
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
                | Players::LeastLife
                | Players::Who(..)
                | Players::ThatPlayer
                | Players::SubgameNonwinners
                | Players::ClashOpponent
                | Players::Unable
                | Players::OpponentsUnable
                | Players::SacrificedThisWay
                | Players::LostLifeThisTurn
                | Players::TargetOrController(_)
                | Players::DamagedThisWay
                | Players::Unpaid
                | Players::WithNumber(_)
                | Players::DidntDiscard(_)
                | Players::DidntDiscardCount { .. }
                | Players::DealtCombatDamageByThisThisTurn
                | Players::AttackedByThisTurn(_)
                | Players::OpponentsWhoAttackedYou
                | Players::OpponentsWho(_)
                | Players::OpponentsControllingMore(_)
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
}

/// The color of adamant's "at least three white mana", which a card says in words where
/// other costs are printed as symbols.
pub(super) fn adamant_color(cost: crate::mana::ManaCost) -> Option<&'static str> {
    match super::words::mana_text(cost).as_str() {
        "{W}{W}{W}" => Some("white"),
        "{U}{U}{U}" => Some("blue"),
        "{B}{B}{B}" => Some("black"),
        "{R}{R}{R}" => Some("red"),
        "{G}{G}{G}" => Some("green"),
        _ => None,
    }
}
