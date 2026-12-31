//! An amount compared with a fixed number: "if you control three or more artifacts".

use super::super::filters::{are_blocking, zone_name};
use super::super::words::{how_many, with_article};
use super::{Ctx, whole_zone};
use crate::Condition;
use crate::Subtype;
use crate::effect::{Amount, Comparison, Objects, PaidAmount, Players, Quality};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// Common phrasings when comparing an amount against a fixed number.
    pub(super) fn compare_fixed(
        &mut self,
        left: Amount,
        comparison: Comparison,
        n: u8,
    ) -> Option<String> {
        let many = how_many(comparison, n);
        match left {
            // "The number of other Caves you control plus ... is three or greater".
            Amount::Sum(..) if comparison == Comparison::AtLeast => {
                let sum = self.amount(left);
                Some(format!(
                    "{sum} is {} or greater",
                    super::super::words::number(n)
                ))
            }
            // "If it wasn't the first land you played this turn".
            Amount::LandsPlayedThisTurn(Players::You)
                if comparison == Comparison::AtLeast && n == 2 =>
            {
                Some("it wasn't the first land you played this turn".to_owned())
            }
            // "If life was paid to activate it".
            Amount::Paid(PaidAmount::LifePaidToActivate(_))
                if comparison == Comparison::AtLeast && n == 1 =>
            {
                Some("life was paid to activate it".to_owned())
            }
            // "If seven or more {E} was paid this way".
            Amount::Paid(PaidAmount::CountersPaid) => {
                Some(format!("{many} {{E}} was paid this way"))
            }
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
            // A full party has four creatures ([CR 700.8a]).
            //
            // [CR 700.8a]: https://yawgatog.com/resources/magic-rules/#R7008a
            Amount::Party(Players::You) if comparison == Comparison::AtLeast && n == 4 => {
                Some("you have a full party".to_owned())
            }
            Amount::Counters(objects, kind) => {
                Some(self.counter_condition(objects, kind, comparison, n))
            }
            Amount::AllCounters(objects) => {
                Some(self.any_counter_condition(*objects, comparison, n))
            }
            // "If X is 6 or more", "while its power is 4 or greater".
            Amount::X if comparison == Comparison::AtLeast => Some(format!("X is {n} or more")),
            // "If X is 2 or less, it enters tapped."
            Amount::X if comparison == Comparison::AtMost => Some(format!("X is {n} or less")),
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
            Amount::Count(Objects::ExiledWithThis)
                if comparison == Comparison::MoreThan && n == 0 =>
            {
                Some(format!("there are cards exiled with {}", self.this))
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
            // "As long as this creature is enchanted by exactly two Auras".
            Amount::Count(objects) if counts_auras_on_this(*objects) => {
                let auras = if n == 1 { "Aura" } else { "Auras" };
                Some(format!("{} is enchanted by {many} {auras}", self.this))
            }
            Amount::Count(objects) => {
                // "If you control thirty or more artifacts".
                let many = super::counters::how_many_counters(comparison, n);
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
                if let Some(phrase) = self.defender_controls(*objects, comparison, n) {
                    return Some(phrase);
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
                    // "You control exactly one creature".
                    let noun = if n == 1 && comparison == Comparison::Equal && verb == "control" {
                        match *objects {
                            Objects::All { filter, .. } => {
                                let kind = super::super::filters::Kind::Permanent;
                                (self.noun_without_you(filter, kind))
                                    .unwrap_or_else(|| self.noun(filter, kind))
                                    .singular(kind)
                            }
                            _ => self.one_of_counted(*objects),
                        }
                    } else {
                        noun
                    };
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
                // "Another creature is on the battlefield", asked when a creature dies: the
                // one that died is in a graveyard.
                if n == 1
                    && comparison == Comparison::AtLeast
                    && self.trigger.is_some_and(|trigger| {
                        trigger.event == crate::TriggerEvent::Dies
                            && matches!(
                                (trigger.subject, objects),
                                (
                                    crate::Subject::A(died),
                                    Objects::All { zone: Zone::Battlefield, filter },
                                ) if died == *filter
                            )
                    })
                {
                    let noun = self.one_of_counted(*objects);
                    let noun = noun.trim_end_matches(" on the battlefield");
                    return Some(format!("another {noun} is on the battlefield"));
                }
                // "There is a Mountain on the battlefield": one anywhere on it.
                if n == 1
                    && comparison == Comparison::AtLeast
                    && matches!(
                        objects,
                        Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }
                    )
                {
                    let thing = with_article(&self.one_of_counted(*objects));
                    return Some(format!("there is {thing}"));
                }
                if let Some(phrase) = self.hosts_controller_controls(*objects, comparison, n) {
                    return Some(phrase);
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
                // "Two or more instant and/or sorcery cards": some of either kind.
                let things = (self.tallied(*objects)).replacen(
                    "instant and sorcery cards",
                    "instant and/or sorcery cards",
                    1,
                );
                // "If there are four or more cards exiled with this artifact".
                let things = if *objects == Objects::ExiledWithThis {
                    things.replacen("the cards", "cards", 1)
                } else {
                    things
                };
                // "No opponent controls a white or blue creature".
                if many == "no" && counts_opponents_colored_permanents(*objects) {
                    let one = self.one_of_counted(*objects);
                    if let Some(one) = one.strip_suffix(" your opponents control") {
                        return Some(format!("no opponent controls {}", with_article(one)));
                    }
                }
                are_blocking(&many, *objects, &things)
                    .or_else(|| are_attached(&many, comparison, *objects, &things))
                    .or_else(|| Some(format!("there are {many} {things}")))
            }
            // "Defending player controls three or more creatures that share a creature type".
            Amount::GreatestSharingCreatureType(objects) => self
                .defender_controls(*objects, comparison, n)
                .map(|said| format!("{said} that share a creature type"))
                .or_else(|| self.you_control_sharing_a_type(*objects, comparison, n)),
            // "If there are three or more basic land types among lands you control".
            Amount::Distinct(Quality::BasicLandType, objects)
                if comparison == Comparison::AtLeast && n > 1 =>
            {
                let among = self.tallied(*objects);
                Some(format!("there are {many} basic land types among {among}"))
            }
            // "There are five colors among permanents you control": five is every color
            // (CR 105.1), so "at least five" goes unsaid.
            Amount::Distinct(Quality::Color, objects)
                if n == 5 && matches!(comparison, Comparison::AtLeast | Comparison::Equal) =>
            {
                let among = self.counted_objects(*objects);
                Some(format!("there are five colors among {among}"))
            }
            // "There are two or more unlocked doors among Rooms you control".
            Amount::UnlockedDoors(objects) => {
                let among = self.counted_objects(*objects);
                Some(format!("there are {many} unlocked doors among {among}"))
            }
            // "There are eight or more different names among unlocked doors of Rooms you
            // control": a Room has the names of its unlocked doors alone.
            Amount::Distinct(Quality::Name, objects)
                if super::super::references::are_rooms(*objects) =>
            {
                let rooms = self.counted_objects(*objects);
                Some(format!(
                    "there are {many} different names among unlocked doors of {rooms}"
                ))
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
            // "There are five or more mana values among cards in your graveyard".
            Amount::Distinct(Quality::ManaValue, objects)
                if matches!(
                    objects,
                    Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        ..
                    }
                ) =>
            {
                let among = self.counted_objects(*objects);
                Some(format!("there are {many} mana values among {among}"))
            }
            // Coven: "you control three or more creatures with different powers", and Field of
            // the Dead's "seven or more lands with different names".
            Amount::Distinct(
                quality @ (crate::Quality::CardType | crate::Quality::PermanentType),
                objects,
            ) => {
                let among = if let Objects::And(left, right) = *objects {
                    let first = self.counted_objects(*left);
                    let second = self.counted_objects(*right);
                    format!("{first} and/or {second}")
                } else {
                    self.counted_objects(*objects)
                };
                let types = quality.singular();
                // What a cost sacrificed is gone, so it is asked about in the past.
                let are = match *objects {
                    Objects::Paid(crate::CostAction::Sacrifice) => "were",
                    _ => "are",
                };
                Some(format!("there {are} {many} {types}s among {among}"))
            }
            Amount::Distinct(quality, objects) => {
                let different = super::super::references::with_different(quality)?;
                let (verb, noun) = self.holding(Amount::Count(objects))?;
                Some(format!(
                    "you {verb} {many} {noun} with different {different}"
                ))
            }
            // A life total is printed in figures: "5 or less life".
            Amount::Life(Players::You) if comparison == Comparison::AtMost && n > 0 => {
                Some(format!("you have {n} or less life"))
            }
            Amount::Life(Players::ThatPlayer) if comparison == Comparison::AtMost && n > 0 => {
                Some(format!("that player has {n} or less life"))
            }
            // "If you have exactly 1 life": a total is a figure here too.
            Amount::Life(Players::You) if comparison == Comparison::Equal => {
                Some(format!("you have exactly {n} life"))
            }
            Amount::Life(Players::You) => Some(format!("you have {many} life")),
            // "As long as you have six or more unspent mana".
            Amount::UnspentMana(Players::You) => Some(format!("you have {many} unspent mana")),
            // "If the creature the opponent controls is dealt excess damage this way", after
            // which "that much" is that damage.
            Amount::ExcessDamage(objects) if n == 1 && comparison == Comparison::AtLeast => {
                Some(self.dealt_excess_damage(objects))
            }
            // "If this creature dealt damage to an opponent this turn": the damage dealt to
            // each opponent is added up, so any of them makes it at least 1.
            Amount::DamageDealtByThisToPlayerThisTurn(Players::EachOpponent)
                if n == 1 && comparison == Comparison::AtLeast =>
            {
                let this = self.this_word();
                Some(format!("{this} dealt damage to an opponent this turn"))
            }
            // "If it has dealt 10 or more damage to that player this turn".
            Amount::DamageDealtByThisToPlayerThisTurn(players)
                if comparison == Comparison::AtLeast =>
            {
                let to = self.player(players);
                Some(format!("it has dealt {n} or more damage to {to} this turn"))
            }
            // "If Chandra has dealt 3 or more damage this turn".
            Amount::DamageBySourceThisTurn(_) if comparison == Comparison::AtLeast => {
                let this = self.this_word();
                Some(format!("{this} has dealt {n} or more damage this turn"))
            }
            Amount::Fewest(players, inner) => {
                super::fewest::fewest_has(players, *inner, comparison, n)
            }
            // "If three or more mana from creatures was spent to cast it", as Inga and Esika says.
            Amount::Paid(PaidAmount::ManaSpentFromType { objects, from })
                if comparison == Comparison::AtLeast =>
            {
                let subject = if matches!(objects, Objects::This | Objects::TriggeredOn) {
                    self.naming(objects, "it".to_owned())
                } else {
                    self.condition_subject(objects)
                };
                let sources = super::super::words::plural_types(from);
                Some(format!(
                    "{many} mana from {sources} was spent to cast {subject}"
                ))
            }
            Amount::Most(players, inner) => super::fewest::most_has(players, *inner, comparison, n),
            // "If no colored mana was spent to cast it", as Void Mirror says.
            Amount::Paid(PaidAmount::ColorsSpentOf(objects))
                if n == 0 && comparison == Comparison::Equal =>
            {
                let subject = if matches!(objects, Objects::This | Objects::TriggeredOn) {
                    self.naming(objects, "it".to_owned())
                } else {
                    self.condition_subject(objects)
                };
                Some(format!("no colored mana was spent to cast {subject}"))
            }
            // "If no mana was spent to cast it", as Lavinia, Azorius Renegade says, and "if
            // at least four mana was spent to cast it", as Sahagin says.
            Amount::Paid(PaidAmount::ManaSpent(objects))
                if comparison == Comparison::AtLeast
                    || (n == 0 && matches!(comparison, Comparison::Equal | Comparison::AtMost)) =>
            {
                let subject = if matches!(objects, Objects::This | Objects::TriggeredOn) {
                    self.naming(objects, "it".to_owned())
                } else {
                    self.condition_subject(objects)
                };
                let much = match comparison {
                    Comparison::AtLeast => format!("at least {}", super::super::words::number(n)),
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
            | Amount::Paid(
                PaidAmount::TotalPowerPaid
                | PaidAmount::CrewPaymentCount
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorSpent(..)
                | PaidAmount::ManaSpent(_)
                | PaidAmount::ManaSpentFrom { .. }
                | PaidAmount::ManaSpentFromType { .. }
                | PaidAmount::SnowManaSpent
                | PaidAmount::UpkeepManaSpent(_)
                | PaidAmount::LifePaidToActivate(_)
                | PaidAmount::EntryLifePaid(_)
                | PaidAmount::TimesReplicated
                | PaidAmount::SacrificedForSpell
                | PaidAmount::EmergeToughness
                | PaidAmount::TimesPaid(_)
                | PaidAmount::TimesKicked
                | PaidAmount::TimesKickedOf(_)
                | PaidAmount::CrewersThisTurn
                | PaidAmount::ColorsSpent
                | PaidAmount::ColorsSpentOf(_)
                | PaidAmount::ActivationColorsSpent
                | PaidAmount::ActivationManaFrom(_)
                | PaidAmount::ManaSpentOnEntrants,
            )
            | Amount::KeptOnTop
            | Amount::DistinctDieResults
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
            | Amount::CountersPutThisWay
            | Amount::GreatestMovedManaValue
            | Amount::DestroyedMatching(_)
            | Amount::SacrificedMatching(_)
            | Amount::PowerExiledMatching(_)
            | Amount::Votes(_)
            | Amount::VotesReceived
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::ManaPaidThisWayBy(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Fraction { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::AbsoluteDifference(..)
            | Amount::Sum(..)
            | Amount::Quotient(..)
            | Amount::Greatest(..)
            | Amount::Least(..)
            | Amount::Party(_)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::StickerTotal { .. }
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::NotedTypes(_)
            | Amount::NameStickers { .. }
            | Amount::TypeWordCount(_)
            | Amount::GenericInCost(_)
            | Amount::AtMost(..)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::DieResult
            | Amount::Life(_)
            | Amount::PlayerCounters(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::ManaSymbols { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::LifeAsTurnBegan(_)
            | Amount::UntappedLandsAsTurnBegan(_)
            | Amount::LandsPlayedThisTurn(_)
            | Amount::CommanderCasts(_)
            | Amount::GreatestCommanderManaValue(_)
            | Amount::IdentityColors(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::AbilitiesAmong(..)
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
            | Amount::NotedOnSpell(_)
            | Amount::TwoToTheX
            | Amount::DamageTakenThisTurn(_)
            | Amount::TimesRegeneratedThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageTakenThisTurnFrom(..)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::GreatestExiledThisTurn(_)
            | Amount::LargestStoredResultGroup(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::WereAttached(_)
            | Amount::AttachedToRecipient(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_) => None,
        }
    }
}

/// Whether `objects` is the opponents' permanents of some color, which Oracle text counts as
/// "no opponent controls a", not as "your opponents control no".
fn counts_opponents_colored_permanents(objects: Objects) -> bool {
    matches!(objects, Objects::All { zone: Zone::Battlefield, filter }
    if filter.conjunction().is_some_and(|parts| {
        parts.contains(&Filter::Whose(&Players::EachOpponent))
            && parts.iter().any(|part| matches!(part, Filter::ColorWords(_)))
    }))
}

/// Whether `objects` is every Aura attached to the source and nothing narrower, such as an
/// Aura you control.
fn counts_auras_on_this(objects: Objects) -> bool {
    let Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(parts),
    } = objects
    else {
        return false;
    };
    let aura = Filter::Subtype(Subtype::Aura);
    let attached = Filter::AttachedTo(&Objects::This);
    parts.contains(&aura)
        && parts.contains(&attached)
        && (parts.iter()).all(|&part| {
            part == aura || part == attached || part == Filter::Types(crate::Types::ENCHANTMENT)
        })
}

/// `said`, the words of `condition`, as a spell's own cost reduction says them: "This spell costs
/// {8} less to cast if you have eight or more instant and/or sorcery cards in your graveyard."
/// A trigger or a static ability says "if there are" of the same count.
pub(in crate::render) fn own_reduction_condition(condition: Condition, said: String) -> String {
    let counts_instants_and_sorceries = matches!(
        condition,
        Condition::Compare(
            Amount::Count(&Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: Players::You,
                filter: Filter::Types(types),
            }),
            ..
        ) if types == crate::Types::INSTANT.union(crate::Types::SORCERY)
    );
    match said.strip_prefix("there are ") {
        Some(rest) if counts_instants_and_sorceries => format!("you have {rest}"),
        _ => said,
    }
}

/// "Two or more Equipment are attached to it", for a count of what is attached to one permanent.
fn are_attached(
    many: &str,
    comparison: Comparison,
    objects: Objects,
    things: &str,
) -> Option<String> {
    let Objects::All {
        filter: Filter::All(of),
        ..
    } = objects
    else {
        return None;
    };
    let on_one = |part: &Filter| {
        matches!(
            part,
            Filter::AttachedTo(Objects::This | Objects::AttachedTo)
        )
    };
    let (attached, host) = things.split_once(" attached to ")?;
    (comparison == Comparison::AtLeast && of.iter().any(on_one))
        .then(|| format!("{many} {attached} are attached to {host}"))
}
