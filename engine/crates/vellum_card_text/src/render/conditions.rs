//! Templates for conditions, including the phrases that compare two amounts.

use super::Ctx;
use super::filters::{Kind, zone_name};
use super::words::{be, color_words, how_many, list, number, starting};
use crate::effect::{Amount, Comparison, Condition, Objects, PaidAmount, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::render::abilities::BURIED;
use crate::{Colors, TurnPhase, TurnPoint, Types};
use designations::holding;
pub(super) use designations::{holder_of, taking, time_of_day};
use turn_history::cast_zone;

/// Echo's intervening "if" (CR 702.30a).
const ECHO_DUE: &str =
    "this permanent came under your control since the beginning of your last upkeep";

mod activation;
mod all;
mod compare;
pub(in crate::render) mod controls;
mod counters;
mod designations;
mod fewest;
mod fixed;
pub(super) use fixed::own_reduction_condition;
mod has;
mod in_each_zone;
mod is;
mod kind;
mod moved;
mod negated;
mod opponents;
pub(super) use opponents::unattackable_unless;
mod players_who;
mod tally;
mod tally_phrases;
mod this_way;
mod turn_history;
mod turns;
mod whole_zone;
mod without_you;
pub(super) use kind::kind_of;
use moved::cast_from_outside_the_hand;
use turns::first_of_turn;
use whole_zone::in_a_single_graveyard;
use whole_zone::whole_zone;
pub(super) use without_you::without_you;

/// The permanents whose colors [`each_one_color`] can word: "they" is the nonartifact creatures
/// the sentence has just named.
const NONARTIFACT_CREATURES: &[Filter] = &[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Types(Types::ARTIFACT)),
];

/// Whether `conditions` ask, of each color in turn, whether there is none of some permanents
/// that lacks it: there is such a color exactly when they all share one.
fn each_one_color(conditions: &[Condition]) -> bool {
    let colors = [
        Colors::WHITE,
        Colors::BLUE,
        Colors::BLACK,
        Colors::RED,
        Colors::GREEN,
    ];
    conditions.len() == colors.len()
        && conditions.iter().zip(colors).all(|(condition, color)| {
            let Condition::Compare(Amount::Count(counted), Comparison::Equal, Amount::Fixed(0)) =
                condition
            else {
                return false;
            };
            let Objects::All {
                zone,
                filter: Filter::All(parts),
            } = **counted
            else {
                return false;
            };
            let [shared @ .., Filter::Not(lacked)] = parts else {
                return false;
            };
            **lacked == Filter::colors_unprinted(color)
                && zone == Zone::Battlefield
                && shared == NONARTIFACT_CREATURES
        })
}

impl Ctx {
    fn is_a_spell(&self) -> bool {
        self.face.is_some_and(crate::Face::is_instant_or_sorcery)
    }

    /// A condition, as it follows "if" or "as long as": "you do", "it was kicked", "an
    /// opponent controls more lands than you", "there are five or more cards in your
    /// graveyard".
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
        if condition == Condition::IN_COMMAND_ZONE {
            return format!("{} is in the command zone", self.this);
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
            Condition::SharesProducedColor(objects) => format!(
                "{} shares a color with the mana that land produced",
                self.objects(objects)
            ),
            Condition::DealtDamageToPlayer => "a player is dealt damage this way".to_owned(),
            Condition::PowerBecameThisWay(n) => format!("its power becomes {n} this way"),
            Condition::SearchedLibraryThisWay => "you search your library this way".to_owned(),
            Condition::EchoDue => ECHO_DUE.to_owned(),
            Condition::HasAnotherActivatedAbility => {
                format!("{} has another activated ability", self.this)
            }
            Condition::TributeNotPaid => "tribute wasn't paid".to_owned(),
            Condition::WasBlockingAtDeath => "it was blocking".to_owned(),
            Condition::ChoseOtherRingBearer => self.chose_other_ring_bearer(true),
            Condition::ItIs(time) => format!("it's {}", time_of_day(time)),
            Condition::GuessedInDraft(card) => {
                format!("you guessed correctly for a card named {card}")
            }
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
            Condition::ActivationCostHasTap => "it has {T} in its activation cost".to_owned(),
            Condition::AnotherPlayerSpentManaToCast => {
                "another player spent mana to cast it".to_owned()
            }
            Condition::RemovedLoyaltyAtLeast(n) => counters::removed_loyalty(n, true),
            Condition::UnattachedFrom(filter) => self.unattached_from(*filter, "was"),
            Condition::ReturnedLandHadNonbasicType => {
                "that land had a nonbasic land type".to_owned()
            }
            Condition::CameUnderControlThisTurn => self.came_under_control(true),
            Condition::ControlledSinceYourTurnBegan => self.controlled_since_turn_began(true),
            Condition::ExploitedByThis => "it exploited that creature".to_owned(),
            Condition::EnteredWithThisAbility => {
                "it was put onto the battlefield with this ability".to_owned()
            }
            Condition::Compare(
                Amount::Paid(PaidAmount::ActivationColorsSpent),
                comparison,
                right,
            ) => self.activation_colors(comparison, right),
            Condition::Compare(Amount::Paid(PaidAmount::CrewPaymentCount), comparison, right) => {
                self.crewed_by(comparison, right)
            }
            Condition::Compare(
                Amount::Power(objects),
                Comparison::AtMost,
                Amount::Least(stat @ crate::Stat::Power, among),
            ) => self.has_the_least(objects, stat, *among),
            Condition::Compare(Amount::Votes(option), Comparison::MoreThan, Amount::Votes(_)) => {
                self.gets_more_votes(option)
            }
            Condition::Compare(left, comparison, right) => {
                Self::a_players_life(left, comparison, right)
                    .or_else(|| Self::some_player_said(condition))
                    .or_else(|| self.one_is_attacking(left, comparison, right))
                    .or_else(|| self.any_attacker_has(left, comparison, right))
                    .unwrap_or_else(|| self.compare(left, comparison, right))
            }
            Condition::Is(Objects::DiedThisTurnDamagedByThis, Filter::Any) => {
                format!("a creature dealt damage by {} this turn died", self.this)
            }
            Condition::Is(objects, Filter::AttackedThisTurn) => {
                format!("{} attacked this turn", self.objects(objects))
            }
            Condition::Is(objects, Filter::BlockedThisTurn) => {
                format!("{} blocked this turn", self.objects(objects))
            }
            Condition::Is(
                Objects::This,
                Filter::AnyOf([Filter::AttackedThisTurn, Filter::BlockedThisTurn]),
            ) => format!(
                "{} attacked or blocked this turn",
                self.objects(Objects::This)
            ),
            Condition::Is(objects, Filter::BlockedOrBecameBlockedSinceYourLastUpkeep) => {
                format!(
                    "{} has blocked or been blocked since your last upkeep",
                    self.objects(objects)
                )
            }
            // "If this creature blocked or was blocked by a blue creature this turn".
            Condition::Is(objects, Filter::BlockedOrBlockedByMatchingThisTurn(by)) => {
                let kind = Kind::Permanent;
                let by = self.noun(*by, kind).indefinite(kind);
                format!(
                    "{} blocked or was blocked by {by} this turn",
                    self.objects(objects)
                )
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
            Condition::Is(objects, Filter::EnlistedThisCombat) => {
                format!("{} enlisted a creature this combat", self.objects(objects))
            }
            Condition::Is(objects, Filter::WasBlockedThisTurn) => {
                format!("{} was blocked this turn", self.objects(objects))
            }
            Condition::Is(objects, Filter::AttackedDuringYourLastTurn) => {
                format!("{} attacked during your last turn", self.objects(objects))
            }
            Condition::Is(objects, Filter::AttackedDuringControllersLastTurn) => {
                let what = self.objects(objects);
                format!("{what} attacked during its controller's last turn")
            }
            Condition::Is(objects, Filter::TurnedUpThisTurn) => {
                format!("{} was turned face up this turn", self.objects(objects))
            }
            Condition::Is(
                Objects::This | Objects::TriggeredOn,
                Filter::AttackingPlayer(players),
            ) => {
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
            Condition::StartedTurnUntapped(objects) => {
                format!("{} started the turn untapped", self.objects(objects))
            }
            Condition::EnteredThisTurn(objects) => {
                format!("{} entered this turn", self.objects(objects))
            }
            Condition::StrictlyGreatestPower(objects) => {
                format!(
                    "{} power is greater than each other creature's power",
                    self.objects_possessive(objects)
                )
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
            Condition::Token(Objects::TriggeredOn) => "that creature was a token".to_owned(),
            Condition::Token(objects) => {
                let what = self.objects(objects);
                format!("{} a token", be(&what, false, true))
            }
            Condition::Cast(objects) => {
                format!("you cast {}", self.condition_subject(objects))
            }
            Condition::WasCast(objects) => {
                let what = self.condition_subject(objects);
                let verb = if self.is_plural(objects) {
                    "were"
                } else {
                    "was"
                };
                format!("{what} {verb} cast")
            }
            // An instant or sorcery asks of itself in the passive voice.
            Condition::CastFrom(Objects::This, Zone::Graveyard) if self.is_a_spell() => {
                "this spell was cast from a graveyard".to_owned()
            }
            Condition::CastFrom(Objects::This, Zone::Hand) if self.is_a_spell() => {
                "this spell was cast from your hand".to_owned()
            }
            Condition::CastFrom(Objects::This, Zone::Exile) if self.is_a_spell() => {
                "this spell was cast from exile".to_owned()
            }
            Condition::CastFrom(objects, zone) => {
                let what = self.condition_subject(objects);
                format!("you cast {what} from {}", cast_zone(zone))
            }
            Condition::EnteredUncast => "it wasn't cast".to_owned(),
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
            Condition::HasGranted { object, ability } => {
                format!("{} has {}", self.objects(object), self.granted(ability))
            }
            Condition::Monstrous(objects) => self.designated(objects, "monstrous", true),
            Condition::Renowned(objects) => self.designated(objects, "renowned", true),
            Condition::AttackingBattle(objects) => {
                self.designated(objects, "attacking a battle", true)
            }
            Condition::AttackingAlone(objects) => self.designated(objects, "attacking alone", true),
            Condition::AttackingThatPlayerAlone(_) => {
                "no other creatures are attacking that player".to_owned()
            }
            Condition::FoughtAlone(objects) => self.fought_alone(objects, true),
            Condition::Sacrificed(objects) => self.sacrificed(objects, true),
            Condition::AttackedOrBlockedThisCombat(objects) => {
                self.combat_declaration(objects, true)
            }
            Condition::HadToAttackThisCombat(objects) => self.had_to_attack(objects, true),
            Condition::AttackedAlongside(what, n) => self.attacked_alongside(what, n, true),
            Condition::AttackedBattleThisTurn(objects) => self.attacked_battle(objects, true),
            Condition::DealtCombatDamageToCreatureThisTurn(objects) => {
                self.damaged_a_creature(objects, true)
            }
            Condition::DamagedAnotherCreatureThisTurn(objects) => {
                self.damaged_another_creature(objects, true)
            }
            Condition::FoughtThisTurn(objects) => self.fought(objects, true),
            Condition::ReceivedExcessThisTurn(objects) => self.received_excess(objects, true),
            Condition::ColoredManaSymbolsAtLeast(objects, least) => {
                self.colored_symbols(objects, least, true)
            }
            Condition::HasSingleTarget(objects) => self.single_target(objects, true),
            Condition::ControlsNoneOf(objects) => {
                let filter = match objects {
                    Objects::Target(n) => self.targets.get(n.index()).map(|spec| spec.filter),
                    _ => None,
                };
                match filter {
                    Some(filter) => {
                        let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
                        format!("you control neither {noun}")
                    }
                    None => format!("you control none of {}", self.objects(objects)),
                }
            }
            Condition::WouldDestroy { spell, objects } => self.would_destroy(spell, objects, true),
            Condition::TargetsControlledCommander(objects) => {
                format!("{} targets a commander you control", self.objects(objects))
            }
            Condition::Paired(objects) => self.paired(objects, true),
            Condition::PairedWithSoulbond(objects) => self.paired_with_soulbond(objects, true),
            Condition::WasControlledBy(o, p) => self.was_controlled(o, p, true),
            Condition::AnyWasControlledBy(o, p) => self.any_was_controlled(o, p, true),
            Condition::ExiledMatching(filter) => self.exiled_matching(filter, true),
            Condition::RolledDoubles => "you rolled doubles".to_owned(),
            Condition::WonFlip => "you win the flip".to_owned(),
            Condition::WonClash => self.won_clash(true),
            Condition::CycledThisNameAtLeast(n) => self.cycled_this_name(n, true),
            Condition::OneSourceDealtAtLeast(n) => {
                format!("a source you controlled dealt {n} or more damage this turn")
            }
            Condition::CastAnotherOfThisName => self.cast_another_of_this_name(true),
            Condition::CastAnother(filter) => self.cast_another(filter, true),
            Condition::PlacedSticker(kind) => super::stickers::placed(kind, true),
            // "If the roll was 4 or higher", of an ability that triggers on one die.
            Condition::RolledAtLeast(n)
                if self.trigger.is_some_and(|trigger| {
                    matches!(trigger.event, crate::TriggerEvent::RolledAtLeast(_))
                        || trigger.event.binds_die_result()
                }) =>
            {
                format!("the roll was {n} or higher")
            }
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
            | Condition::BeganAsMonarch(_)
            | Condition::PlayerCastSameNameThisTurn(..)
            | Condition::DamageHistory(_) => self.noted_this_turn(condition, true),
            Condition::TurnOf(players) => format!("it's {} turn", self.possessive(players)),
            Condition::PlayedLandThisTurn => "you played a land this turn".to_owned(),
            Condition::CardsAboveInGraveyard(objects, filter, n) => {
                self.cards_above(objects, *filter, n, "is")
            }
            Condition::CardDirectlyAboveInGraveyard(objects, filter) => {
                self.card_directly_above(objects, *filter, "is")
            }
            Condition::StartingDeckAtLeast(n) => {
                format!("you had {n} or more cards in your starting deck")
            }
            Condition::IsExtraTurn => "it's an extra turn".to_owned(),
            Condition::DefenderAtMaxOpponentLife => {
                "no opponent has more life than that player".to_owned()
            }
            Condition::BeenAttackedThisStep(players) => self.been_attacked(players, false),
            Condition::DeclareAttackersWithMultipleDefenders => {
                "it's the declare attackers step and you're attacking two or more opponents"
                    .to_owned()
            }
            Condition::AttackedYouLastTurn(_)
            | Condition::AttackedYouThisCombat(_)
            | Condition::HigherLifeThanAnotherOpponent(_) => self.of_opponents(condition, true),
            Condition::AttackedPlayerThisTurn { attacker, defender } => {
                self.attacked_player(attacker, defender, true)
            }
            Condition::AttackedPlayerThisTurnWith {
                attacker,
                filter,
                defender,
            } => self.attacked_player_with(attacker, *filter, defender, true),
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
            Condition::AttackingDesignation(designation) => {
                format!("you're attacking {}", holder_of(designation))
            }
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
            Condition::ChosenColorMostCommon => {
                "the chosen color is the most common color among nontoken permanents the chosen \
                 player controls but isn't tied for most common"
                    .to_owned()
            }
            Condition::MostCommonColor(color) => format!(
                "{} is the most common color among all permanents or is tied for most common",
                color_words(color)
            ),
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
            | Condition::ShareColor(_)
            | Condition::SameColors(_) => self.sharing(condition, true),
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
                if each_one_color(conditions) {
                    return "they all share a color".to_owned();
                }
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
                if let Some(said) = designations::you_or_attacked_holds(conditions) {
                    return said;
                }
                let each: Vec<String> = conditions.iter().map(|&c| self.condition(c)).collect();
                if let Some(said) = tally_phrases::scried_or_surveilled(conditions, &each) {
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
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::CreatedThisWay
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
            | Objects::TopOfYourGraveyard(_)
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_)
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BandedWith(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedThisTurnBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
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

impl Ctx {
    /// "This card is in your graveyard with three or more creature cards above it", with `is`
    /// for the verb or its negation.
    fn cards_above(&mut self, objects: Objects, filter: Filter, n: u8, is: &str) -> String {
        let what = self.objects(objects);
        let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
        let n = super::words::number(n);
        format!("{what} {is} in your graveyard with {n} or more {cards} above it")
    }

    /// "This card is in your graveyard with a creature card directly above it".
    pub(super) fn card_directly_above(
        &mut self,
        objects: Objects,
        filter: Filter,
        is: &str,
    ) -> String {
        let what = self.objects(objects);
        let card = self
            .noun(filter, Kind::Card(None))
            .indefinite(Kind::Card(None));
        format!("{what} {is} in your graveyard with {card} directly above it")
    }
}
