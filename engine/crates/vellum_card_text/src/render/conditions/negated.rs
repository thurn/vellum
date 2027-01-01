//! The words of a condition that must not hold: "if you don't control an artifact".

use super::super::Ctx;
use super::super::words::{be, color_words, number, starting};
use super::designations::{holding, time_of_day};
use super::turn_history::cast_zone;
use super::turns::{first_of_turn, invert_comparison};
use super::{ECHO_DUE, counters};
use crate::effect::{Amount, Comparison, Condition, Objects, Players};

impl Ctx {
    /// "If it isn't a token", "if you lose the flip", "if you don't".
    pub(super) fn negated(&mut self, condition: Condition) -> String {
        match condition {
            Condition::AbilityNotUsedThisTurn => {
                "you have added mana with this ability this turn".to_owned()
            }
            Condition::Did | Condition::DidEach => "you don't".to_owned(),
            Condition::SharesProducedColor(objects) => format!(
                "{} doesn't share a color with the mana that land produced",
                self.objects(objects)
            ),
            Condition::DealtDamageToPlayer => "no player is dealt damage this way".to_owned(),
            Condition::PowerBecameThisWay(n) => format!("its power doesn't become {n} this way"),
            Condition::SearchedLibraryThisWay => {
                "you don't search your library this way".to_owned()
            }
            // "If you don't control a Ring-bearer": the negation of "you control a ...".
            Condition::Compare(Amount::Count(objects), Comparison::AtLeast, Amount::Fixed(1))
                if self.controls_one(*objects).is_some() =>
            {
                let controls = self.controls_one(*objects).unwrap_or_default();
                super::controls::without_control(&controls, "you control", "you don't control")
            }
            // "Cast this spell only if no permanents named Tidal Influence are on the
            // battlefield."
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: crate::Zone::Battlefield,
                    filter: crate::Filter::Named(name),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ) => format!("no permanents named {name} are on the battlefield"),
            Condition::EchoDue => format!("it's not the case that {ECHO_DUE}"),
            Condition::HasAnotherActivatedAbility => {
                format!("{} has no other activated abilities", self.this)
            }
            Condition::TributeNotPaid => "tribute was paid".to_owned(),
            Condition::WasBlockingAtDeath => "it wasn't blocking".to_owned(),
            Condition::ChoseOtherRingBearer => self.chose_other_ring_bearer(false),
            Condition::ItIs(crate::TimeOfDay::Neither) => "it's day or night".to_owned(),
            Condition::ItIs(time) => format!("it isn't {}", time_of_day(time)),
            Condition::GuessedInDraft(card) => {
                format!("you didn't guess correctly for a card named {card}")
            }
            Condition::Paid(kind) => self.paid_condition(kind, false),
            Condition::WasCastWith(objects, kind) => self.was_cast_with(objects, kind, false),
            Condition::SpentMana(cost) => {
                format!(
                    "{} wasn't spent to cast it",
                    super::super::words::mana_text(cost)
                )
            }
            Condition::ActivationSpentFrom(from) => format!(
                "no mana from {} was spent to activate this ability",
                super::super::words::with_article(from.name())
            ),
            Condition::SpentSnowMana => "{S} wasn't spent to cast this spell".to_owned(),
            Condition::SpentSnowManaOfSpellsColor => {
                "{S} of any of that spell's colors wasn't spent to cast it".to_owned()
            }
            Condition::ReturnedLandHadNonbasicType => {
                "that land didn't have a nonbasic land type".to_owned()
            }
            Condition::UnattachedFrom(filter) => self.unattached_from(*filter, "wasn't"),
            Condition::RemovedLoyaltyAtLeast(n) => counters::removed_loyalty(n, false),
            Condition::ActivationCostHasX => {
                format!("{} doesn't contain {{X}}", self.triggering_costs())
            }
            Condition::AnotherPlayerSpentManaToCast => {
                "no other player spent mana to cast it".to_owned()
            }
            Condition::ActivationCostHasTap => {
                "it doesn't have {T} in its activation cost".to_owned()
            }
            Condition::CameUnderControlThisTurn => self.came_under_control(false),
            Condition::ControlledSinceYourTurnBegan => self.controlled_since_turn_began(false),
            Condition::ExploitedByThis => "it didn't exploit that creature".to_owned(),
            Condition::EnteredWithThisAbility => {
                "it wasn't put onto the battlefield with this ability".to_owned()
            }
            Condition::Is(objects, filter) => self.is_not_condition(objects, filter),
            Condition::CardIs(objects, filter) => self.card_is(objects, filter, false),
            Condition::FirstCountersThisTurn(_)
            | Condition::FirstTimeTappedThisTurn(_)
            | Condition::FirstCountersOfKindThisTurn(..) => self.first_time(condition, "it isn't"),
            Condition::PutCounterThisTurn(who, what, kind) => {
                self.put_counter(who, what, kind, false)
            }
            Condition::ReceivedCounterThisTurn(what) => self.received_counter(what, false),
            Condition::StartedTurnUntapped(objects) => {
                format!("{} didn't start the turn untapped", self.objects(objects))
            }
            Condition::EnteredThisTurn(objects) => {
                format!("{} didn't enter this turn", self.objects(objects))
            }
            Condition::StrictlyGreatestPower(objects) => {
                format!(
                    "{} power isn't greater than each other creature's power",
                    self.objects_possessive(objects)
                )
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
            Condition::WasCast(objects) => {
                let what = self.condition_subject(objects);
                let verb = if self.is_plural(objects) {
                    "weren't"
                } else {
                    "wasn't"
                };
                format!("{what} {verb} cast")
            }
            Condition::CastFrom(objects, zone) => {
                let what = self.condition_subject(objects);
                format!("you didn't cast {what} from {}", cast_zone(zone))
            }
            Condition::EnteredUncast => "it was cast".to_owned(),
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
            Condition::HasGranted { object, ability } => {
                format!(
                    "{} doesn't have {}",
                    self.objects(object),
                    self.granted(ability)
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
            Condition::AttackingThatPlayerAlone(_) => {
                "another creature is attacking that player".to_owned()
            }
            Condition::FoughtAlone(objects) => self.fought_alone(objects, false),
            Condition::Sacrificed(objects) => self.sacrificed(objects, false),
            Condition::AttackedOrBlockedThisCombat(objects) => {
                self.combat_declaration(objects, false)
            }
            Condition::HadToAttackThisCombat(objects) => self.had_to_attack(objects, false),
            Condition::AttackedAlongside(what, n) => self.attacked_alongside(what, n, false),
            Condition::AttackedBattleThisTurn(objects) => self.attacked_battle(objects, false),
            Condition::DealtCombatDamageToCreatureThisTurn(objects) => {
                self.damaged_a_creature(objects, false)
            }
            Condition::DamagedAnotherCreatureThisTurn(objects) => {
                self.damaged_another_creature(objects, false)
            }
            Condition::FoughtThisTurn(objects) => self.fought(objects, false),
            Condition::ReceivedExcessThisTurn(objects) => self.received_excess(objects, false),
            Condition::ColoredManaSymbolsAtLeast(objects, least) => {
                self.colored_symbols(objects, least, false)
            }
            Condition::HasSingleTarget(objects) => self.single_target(objects, false),
            Condition::ControlsNoneOf(objects) => {
                format!("you control one of {}", self.objects(objects))
            }
            Condition::WouldDestroy { spell, objects } => self.would_destroy(spell, objects, false),
            Condition::TargetsControlledCommander(objects) => format!(
                "{} doesn't target a commander you control",
                self.objects(objects)
            ),
            Condition::Paired(objects) => self.paired(objects, false),
            Condition::PairedWithSoulbond(objects) => self.paired_with_soulbond(objects, false),
            Condition::WasControlledBy(objects, players) => {
                self.was_controlled(objects, players, false)
            }
            Condition::AnyWasControlledBy(objects, players) => {
                self.any_was_controlled(objects, players, false)
            }
            Condition::ExiledMatching(filter) => self.exiled_matching(filter, false),
            Condition::RolledDoubles => "you didn't roll doubles".to_owned(),
            Condition::WonFlip => "you lose the flip".to_owned(),
            Condition::WonClash => self.won_clash(false),
            Condition::CycledThisNameAtLeast(n) => self.cycled_this_name(n, false),
            Condition::OneSourceDealtAtLeast(n) => {
                format!("no source you controlled dealt {n} or more damage this turn")
            }
            Condition::CastAnotherOfThisName => self.cast_another_of_this_name(false),
            Condition::CastAnother(filter) => self.cast_another(filter, false),
            Condition::PlacedSticker(kind) => super::super::stickers::placed(kind, false),
            Condition::RolledAtLeast(n) => format!("none of those results was {n} or higher"),
            Condition::BentAll(players) => self.done_all_four(players, false),
            Condition::FaceDownPlay(players) => self.face_down_play(players, false),
            Condition::DrewInDrawStep(_)
            | Condition::HadNoCardsInHandAtTurnStart(_)
            | Condition::BeganAsMonarch(_)
            | Condition::PlayerCastSameNameThisTurn(..)
            | Condition::DamageHistory(_) => self.noted_this_turn(condition, false),
            Condition::TurnOf(players) => format!("it isn't {} turn", self.possessive(players)),
            Condition::PlayedLandThisTurn => "you didn't play a land this turn".to_owned(),
            Condition::CardsAboveInGraveyard(objects, filter, n) => {
                self.cards_above(objects, *filter, n, "isn't")
            }
            Condition::CardDirectlyAboveInGraveyard(objects, filter) => {
                self.card_directly_above(objects, *filter, "isn't")
            }
            Condition::StartingDeckAtLeast(n) => {
                format!("you had fewer than {n} cards in your starting deck")
            }
            Condition::IsExtraTurn => "it isn't an extra turn".to_owned(),
            Condition::DefenderAtMaxOpponentLife => {
                "an opponent has more life than that player".to_owned()
            }
            Condition::BeenAttackedThisStep(players) => self.been_attacked(players, true),
            Condition::DeclareAttackersWithMultipleDefenders => {
                "it isn't the declare attackers step or you aren't attacking \
                two or more opponents"
                    .to_owned()
            }
            Condition::AttackedYouLastTurn(_)
            | Condition::AttackedYouThisCombat(_)
            | Condition::HigherLifeThanAnotherOpponent(_) => self.of_opponents(condition, false),
            Condition::AttackedPlayerThisTurn { attacker, defender } => {
                self.attacked_player(attacker, defender, false)
            }
            Condition::AttackedPlayerThisTurnWith {
                attacker,
                filter,
                defender,
            } => self.attacked_player_with(attacker, *filter, defender, false),
            Condition::During { turn, point } => format!("it isn't {}", self.during(turn, point)),
            Condition::FirstOfTurn(step) => format!("it isn't {}", first_of_turn(step)),
            Condition::StartingPlayer(players) => {
                format!(
                    "{} the starting player",
                    starting(&self.player(players), false)
                )
            }
            Condition::IsPlayer(who, among) => self.is_player(who, among, false),
            Condition::AttackingDesignation(designation) => {
                format!("you aren't attacking {}", super::holder_of(designation))
            }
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
            Condition::ChosenColorMostCommon => {
                "the chosen color isn't the most common color among nontoken permanents the chosen \
                 player controls or is tied for most common"
                    .to_owned()
            }
            Condition::MostCommonColor(color) => format!(
                "{} is neither the most common color among all permanents nor tied for most common",
                color_words(color)
            ),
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
            | Condition::ShareColor(_)
            | Condition::SameColors(_) => self.sharing(condition, false),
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
            Condition::Compare(left, Comparison::Equal, right)
                if let Some(text) = self.dead_power_differed(left, right) =>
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
}
