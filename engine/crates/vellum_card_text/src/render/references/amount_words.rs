//! What an amount says ([`Amount`]).

use super::{Ctx, count_of, quantity};
use crate::CounterKind;
use crate::effect::Objects;
use crate::effect::Players;
use crate::effect::{Amount, PaidAmount};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::render::filters::Kind;

impl Ctx {
    /// A number as Oracle text says it after "equal to": "3", "X", "the number of creatures
    /// you control", "that spell's mana value".
    pub(in crate::render) fn amount(&mut self, amount: Amount) -> String {
        let amount = quantity::one_division(amount);
        if let Some(said) = Self::other_spells(amount) {
            return said;
        }
        if let Some(number) = super::super::amounts::fixed_product(amount) {
            return number;
        }
        match amount {
            Amount::Fixed(n)
            | Amount::Divided {
                total: crate::DividedTotal::Fixed(n),
                ..
            } => n.to_string(),
            Amount::DividedEvenly { .. } => unreachable!("read as `Divided` above"),
            Amount::X
            | Amount::TriggeringX
            | Amount::Divided {
                total: crate::DividedTotal::X | crate::DividedTotal::Carried,
                ..
            } => "X".to_owned(),
            Amount::Divided {
                total: crate::DividedTotal::Of(amount) | crate::DividedTotal::UpTo(amount),
                ..
            }
            | Amount::OfEach(amount)
            | Amount::NotedOnSpell(amount) => self.amount(*amount),
            Amount::ThatMany if let Some(result) = self.result => result.to_owned(),
            Amount::ThatMany if let Some(counted) = self.counted => counted.number().to_owned(),
            Amount::ThatMany => self
                .paid_this_way
                .clone()
                .unwrap_or_else(|| "that many".to_owned()),
            Amount::TriggeringTargets => "that many".to_owned(),
            Amount::Carried => match self.ability.and_then(|a| a.trigger()) {
                Some(t)
                    if matches!(
                        t.event,
                        crate::TriggerEvent::Acts(acts)
                            if acts.has(crate::Act::Scry)
                                && acts.within(crate::Acts::of(crate::Act::Scry))
                    ) =>
                {
                    "the number of cards looked at while scrying this way".to_owned()
                }
                Some(t)
                    if matches!(
                        t.event,
                        crate::TriggerEvent::DealtExcessNoncombatDamage
                            | crate::TriggerEvent::DealtExcessDamage
                    ) =>
                {
                    "that excess damage".to_owned()
                }
                Some(t)
                    if t.event == crate::TriggerEvent::Mana(crate::ManaEvent::AbilityResolves) =>
                {
                    format!("the amount of mana {} produced", self.this)
                }
                Some(t) if t.event == crate::TriggerEvent::CombatDamageBatch => {
                    "the amount of damage those creatures dealt to that player".to_owned()
                }
                Some(t) if t.event == crate::TriggerEvent::CombatDamageBatchOrBattle => {
                    "the amount of damage those creatures dealt to that player or battle".to_owned()
                }
                // "Gets +X/+X until end of turn, where X is the amount of life you gained."
                Some(t) if t.event == crate::TriggerEvent::GainsLife && self.where_x => {
                    "the amount of life you gained".to_owned()
                }
                _ => "that amount".to_owned(),
            },
            Amount::Paid(PaidAmount::CountersPaid)
                if let Some((kind, _)) = self.counters_removed() =>
            {
                format!("the number of {} counters removed this way", kind.name())
            }
            Amount::Paid(PaidAmount::CountersPaid) => "the amount of {E} paid this way".to_owned(),
            Amount::Paid(PaidAmount::TotalPowerPaid) if self.where_x => {
                "the total power of the creatures sacrificed this way".to_owned()
            }
            Amount::Paid(PaidAmount::TotalPowerPaid) => {
                "the total power of the sacrificed creatures".to_owned()
            }
            Amount::KeptOnTop => "the number of cards you put on top of your library".to_owned(),
            Amount::DistinctDieResults => "the number of different results".to_owned(),
            Amount::ChosenBefore => "the number of creatures chosen before it".to_owned(),
            Amount::DestroyedThisWay => format!(
                "the number of {}s destroyed this way",
                self.destroyed_kind()
            ),
            Amount::CountersPutThisWay => {
                "the number of counters put on creatures this way".to_owned()
            }
            Amount::ManaValueDestroyed => {
                "the total mana value of permanents destroyed this way".to_owned()
            }
            Amount::TimesResolvedThisTurn => {
                "the number of times this ability has resolved this turn".to_owned()
            }
            Amount::SpellsCastBefore => {
                "the number of other spells cast before it this turn".to_owned()
            }
            Amount::YourInstantsAndSorceriesCastBefore => {
                "the number of other instant and sorcery spells you've cast before it this turn"
                    .to_owned()
            }
            Amount::InstantsAndSorceriesCastBefore => {
                "the number of instant and sorcery spells cast before that spell this turn"
                    .to_owned()
            }
            Amount::GreatestDamageThisTurn => {
                "the greatest amount of damage dealt by a source to a permanent or player this turn"
                    .to_owned()
            }
            Amount::ModesChosen => "the number of times you chose a mode for that spell".to_owned(),
            Amount::PermanentAndSpellColorsThisTurn => {
                "the number of colors among permanents you control and spells you've cast this turn"
                    .to_owned()
            }
            Amount::ChosenNumber => "the chosen number".to_owned(),
            Amount::TwoToTheX => "2ˣ".to_owned(),
            Amount::Paid(PaidAmount::TimesReplicated) => {
                "the number of times its replicate cost was paid".to_owned()
            }
            Amount::Paid(PaidAmount::CrewersThisTurn) => {
                "the number of creatures that crewed it this turn".into()
            }
            Amount::DamageTakenThisTurn(Objects::This) => {
                "the amount of damage dealt to it this turn".into()
            }
            Amount::TimesRegeneratedThisTurn(_) => {
                "the number of times it regenerated this turn".into()
            }
            Amount::DamageTakenFromThisTurn { victim, by } => self.damage_taken_from(victim, by),
            Amount::DamageTakenThisTurnFrom(victim, sources) => {
                self.damage_from_others(victim, sources)
            }
            Amount::DamageBySourceThisTurn(_) => format!(
                "the amount of damage {} has dealt this turn",
                self.this_word()
            ),
            Amount::GreatestExiledThisTurn(_) => {
                "the greatest number noted for it this turn".to_owned()
            }
            Amount::LargestStoredResultGroup(_) => {
                "the greatest number of stored results on it of the same value".to_owned()
            }
            Amount::AttacksThisTurn(objects) => {
                format!(
                    "the number of times {} attacked this turn",
                    self.objects(objects)
                )
            }
            Amount::DamageDealtByThisToPlayerThisTurn(players) => format!(
                "the amount of damage it has dealt to {} this turn",
                self.player(players)
            ),
            Amount::AsCast(amount) => format!("{} as you cast this spell", self.amount(*amount)),
            // Of a target, which the instruction has just named.
            Amount::DamageTakenThisTurn(_) => "the damage already dealt to it this turn".to_owned(),
            Amount::Paid(PaidAmount::TimesKicked) => "the number of times it was kicked".to_owned(),
            Amount::Paid(PaidAmount::TimesPaid(index)) => {
                format!("the number of times you paid {}", self.repeated_cost(index))
            }
            Amount::Paid(PaidAmount::TimesKickedOf(_)) => {
                "the number of times that spell was kicked".to_owned()
            }
            Amount::Paid(PaidAmount::SacrificedForSpell) => {
                "the number of creatures sacrificed this way".to_owned()
            }
            Amount::ManaValue(Objects::RevealedBy(Players::EachPlayer)) => {
                "the total mana value of all cards revealed this way".to_owned()
            }
            Amount::Paid(PaidAmount::EmergeToughness) => {
                "the sacrificed creature's toughness".to_owned()
            }
            Amount::Paid(PaidAmount::ColorsSpent) => {
                "the number of colors of mana spent to cast this spell".into()
            }
            Amount::Paid(PaidAmount::ActivationColorsSpent) => {
                "the number of colors of mana spent to activate this ability".into()
            }
            Amount::Paid(PaidAmount::ActivationManaFrom(from)) => {
                super::super::dice::activation_mana(from)
            }
            Amount::Paid(PaidAmount::ColorsSpentOf(objects)) => format!(
                "the number of colors of mana spent to cast {}",
                self.objects(objects)
            ),
            Amount::Paid(PaidAmount::ManaSpentOnEntrants) => {
                "the amount of mana spent to cast them".into()
            }
            Amount::Paid(PaidAmount::ManaSpent(objects)) => {
                format!("the amount of mana spent to cast {}", self.objects(objects))
            }
            Amount::Paid(PaidAmount::ColorSpent(objects, color)) => format!(
                "the amount of {} mana spent to cast {}",
                super::super::words::symbol(color),
                self.objects(objects)
            ),
            Amount::Paid(PaidAmount::ColorSpentOnX(color)) => {
                format!(
                    "the amount of {} spent on X",
                    super::super::words::symbol(color)
                )
            }
            Amount::Paid(PaidAmount::ManaSpentFrom { objects, from }) => {
                self.mana_from(objects, from)
            }
            Amount::Paid(PaidAmount::ManaSpentFromType { objects, from }) => format!(
                "the amount of mana from {} spent to cast {}",
                super::super::words::plural_types(from),
                self.cast_object(objects)
            ),
            // "The amount of {S} spent to cast this spell".
            Amount::Paid(PaidAmount::SnowManaSpent) => {
                "the amount of {S} spent to cast this spell".into()
            }
            Amount::DieResult => "the result".into(),
            Amount::Paid(PaidAmount::UpkeepManaSpent(colors)) => format!(
                "the amount of {} spent this way",
                count_of::upkeep_color_symbols(colors)
            ),
            Amount::ThoseOf(players) => {
                let who = self.player(players);
                format!("the number of them {who} controlled")
            }
            // Every hand at once is said as a total.
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter: Filter::Any,
            }) if **players == Players::EachPlayer => {
                "the total number of cards in all players' hands".to_owned()
            }
            Amount::DestroyedMatching(&filter) => {
                let (those, whose) = self.kind_that_left(filter, true);
                format!("the number of {those}{whose} destroyed this way")
            }
            Amount::SacrificedMatching(&filter) => {
                let (those, whose) = self.kind_that_left(filter, true);
                format!("the number of {those}{whose} sacrificed this way")
            }
            Amount::PowerExiledMatching(&filter) => {
                let (those, whose) = self.kind_that_left(filter, true);
                format!("the total power of {those}{whose} exiled this way")
            }
            Amount::GreatestMovedManaValue => {
                "the greatest mana value among those cards".to_owned()
            }
            Amount::NontokensExiledThisWay => {
                "the number of nontoken permanents exiled this way".to_owned()
            }
            Amount::Votes(option) => format!("the number of {}s", self.vote_for(option)),
            Amount::VotesReceived => "the number of votes received".to_owned(),
            Amount::Most(Players::EachPlayer, &Amount::DiscardedThisWayBy(Players::You)) => {
                "the greatest number of cards a player discarded this way".to_owned()
            }
            Amount::DiscardedThisWayBy(players) => {
                let who = self.player(players);
                format!("the number of cards {who} discarded this way")
            }
            Amount::LifePaidThisWayBy(players) => {
                let who = self.player(players);
                format!("the amount of life {who} paid this way")
            }
            Amount::ManaPaidThisWayBy(players) => {
                let who = self.player(players);
                format!("the amount of mana {who} paid this way")
            }
            Amount::ShuffledFor(players) => {
                let who = self.player(players);
                format!(
                    "the number of cards and permanents {who} shuffled into their library this way"
                )
            }
            Amount::Count(objects) => format!("the number of {}", self.tallied(*objects)),
            // A sacrifice as it entered that gives it no counters is not called devour.
            Amount::Devoured(Objects::This)
                if let Some(filter) = self.face.and_then(|face| {
                    (face.abilities.iter())
                        .filter_map(crate::Ability::replacement)
                        .find_map(|r| match crate::ability::devour_of(r) {
                            Some((0, filter)) => Some(untapped_aside(*filter)),
                            _ => None,
                        })
                }) =>
            {
                let those = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("the number of {those} sacrificed as it entered")
            }
            Amount::Devoured(objects) => {
                format!("the number of creatures {} devoured", self.objects(objects))
            }
            Amount::DevouredMatching(objects, &filter) => self.devoured_matching(objects, filter),
            Amount::TimesMutated(_) => format!("the number of times {} has mutated", self.this),
            Amount::WereAttached(&filter) => self.number_attached(filter),
            Amount::AttachedToRecipient(&filter) => {
                let what = self.attachment_noun(filter, true);
                format!("the number of {what} attached to that creature")
            }
            // Counted as it left the battlefield, in the words of a count.
            Amount::WerePermanents(&filter) => {
                let counted = Objects::All {
                    zone: crate::Zone::Battlefield,
                    filter,
                };
                format!("the number of {}", self.tallied(counted))
            }
            Amount::BushidoPoints(&objects) => {
                format!(
                    "the number of points of bushido {} has",
                    self.objects(objects)
                )
            }
            Amount::PlayersAttacked => "the number of players you attacked this combat".to_owned(),
            Amount::Paid(PaidAmount::CrewPaymentCount) => {
                "the number of creatures that crewed it".to_owned()
            }
            Amount::Times(2, amount) => format!("twice {}", self.amount(*amount)),
            Amount::Times(n, amount) => format!("{n} times {}", self.amount(*amount)),
            // The number leads what a cost took: "2 plus the sacrificed permanent's mana value".
            Amount::Plus(n, amount @ Amount::ManaValue(Objects::Paid(_))) => {
                format!("{n} plus {}", self.amount(*amount))
            }
            Amount::Plus(n, amount) => format!("{} plus {n}", self.amount(*amount)),
            Amount::Difference(
                &Amount::Fixed(n),
                &Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
            ) => format!("{n} minus the highest life total among players"),
            // "3 minus the number of cards they discarded this way".
            Amount::Difference(&Amount::Fixed(n), gone @ &Amount::DiscardedThisWayBy(_)) => {
                format!("{n} minus {}", self.amount(*gone))
            }
            Amount::Difference(
                &Amount::Life(Players::You),
                &Amount::Most(Players::EachOpponent, &Amount::Life(Players::You)),
            ) => {
                "your life total minus the life total of an opponent with the most life".to_owned()
            }
            // The "if" before it has said both numbers.
            // "The number of cards you've drawn this turn minus one".
            Amount::Difference(tally @ Amount::Tally(..), &Amount::Fixed(n)) => {
                format!(
                    "{} minus {}",
                    self.amount(*tally),
                    super::super::words::number(n)
                )
            }
            // "... where X is the number of cards in their hand minus 4": X has nothing before
            // it to be the difference of.
            Amount::Difference(more, &Amount::Fixed(n)) if self.where_x => {
                format!("{} minus {n}", self.amount(*more))
            }
            Amount::Difference(more, less) if self.where_x => {
                format!("{} minus {}", self.amount(*more), self.amount(*less))
            }
            Amount::Difference(
                &Amount::Count(&all),
                &Amount::Count(&Objects::ExceptThoseOf(&rest, &players)),
            ) => self
                .buried_that_were_theirs(all, rest, players)
                .unwrap_or_else(|| "the difference".to_owned()),
            Amount::Difference(..) => "the difference".to_owned(),
            Amount::Quotient(of, _) => {
                format!("{} divided evenly, rounded down,", self.amount(*of))
            }
            Amount::AbsoluteDifference(a, b) => self.difference_between(*a, *b),
            Amount::Sum(a, b) if a == b => format!("twice {}", self.amount(*a)),
            Amount::Sum(a, b) => match self.moves_from_either(*a, *b) {
                Some(moved) => moved,
                None => format!("{} plus {}", self.amount(*a), self.amount(*b)),
            },
            Amount::DividedBy { of, by } => self.divided_amount(*of, by),
            Amount::Half { of, round_up } => self.half(*of, round_up),
            Amount::Fraction {
                of,
                divisor,
                round_up,
            } => self.fraction(*of, divisor, round_up),
            Amount::Greatest(stat, objects) => self.greatest(stat, *objects),
            Amount::Least(stat, objects) => self.least(stat, *objects),
            Amount::Distinct(quality, objects) => self.distinct(quality, *objects),
            Amount::AllPlayerCounters(players) => {
                format!("the number of counters on {}", self.player(players))
            }
            Amount::MatchingManaValues(objects) => format!(
                "the number of cards among {} that have the same mana value as another of them",
                self.counted_objects(*objects)
            ),
            Amount::UnlockedDoors(objects) => format!(
                "the number of unlocked doors among {}",
                self.counted_objects(*objects)
            ),
            Amount::AbilitiesAmong(listed, objects) => self.abilities_among(listed, *objects),
            Amount::GreatestSharingCreatureType(objects) => {
                self.greatest_sharing_creature_type(*objects)
            }
            Amount::ExcessDamage(_) => "the excess damage dealt this way".to_owned(),
            Amount::UnspentMana(players) => {
                format!("the amount of unspent mana {} has", self.player(players))
            }
            Amount::UnspentManaOf(players, color) => self.unspent_of(players, color),
            Amount::Party(players) => {
                format!(
                    "the number of creatures in {} party",
                    self.possessive(players)
                )
            }
            Amount::Power(objects @ Objects::Target(n)) if self.named_graveyard_card(n) => {
                format!("{} power", self.naming(objects, "that card's".to_owned()))
            }
            // "The power of the chosen creature or card" (Close Encounter).
            Amount::Power(Objects::Paid(action @ crate::CostAction::Choose)) => {
                format!("the power of {}", self.paid_noun(action))
            }
            Amount::Power(objects @ (Objects::All { .. } | Objects::ExiledWithThis)) => {
                format!("the total power of {}", self.counted_objects(objects))
            }
            // "The exiled creature card's power".
            Amount::Power(Objects::Matching(&Objects::ExiledWithThis, filter)) => {
                format!("{} power", self.exiled_card_that_is(filter))
            }
            Amount::Toughness(Objects::Matching(&Objects::ExiledWithThis, filter)) => {
                format!("{} toughness", self.exiled_card_that_is(filter))
            }
            Amount::Toughness(objects @ (Objects::All { .. } | Objects::ExiledWithThis)) => {
                format!("the total toughness of {}", self.counted_objects(objects))
            }
            // "Their total power", of the creatures that the trigger saw attack.
            Amount::Power(Objects::Carried) if self.carries_attackers() => {
                "their total power".to_owned()
            }
            Amount::Power(objects) => self.power_of(objects),
            Amount::BasePower(objects) => {
                format!("{} base power", self.objects_possessive(objects))
            }
            Amount::Toughness(objects) => self.toughness_of(objects),
            // After naming one target card in a graveyard, Oracle says "that card's mana value".
            Amount::ManaValue(objects @ Objects::Target(n)) if self.named_graveyard_card(n) => {
                format!(
                    "{} mana value",
                    self.naming(objects, "that card's".to_owned())
                )
            }
            // "The total mana value of other permanents you control", "the total mana value of
            // cards you own in exile".
            Amount::ManaValue(
                objects @ (Objects::Other(Objects::All { .. })
                | Objects::All { .. }
                | Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    ..
                }),
            ) => {
                format!("the total mana value of {}", self.counted_objects(objects))
            }
            // Right after a discard, "its" would read as the object acting: "That player
            // loses life equal to the discarded card's mana value".
            // In the ability that the discard made, it is "that card".
            Amount::ManaValue(Objects::Discarded) if self.carried_as.is_some() => {
                "that card's mana value".to_owned()
            }
            // "Where X is the revealed card's mana value", after a player reveals a card at
            // random and a creature is changed by it.
            Amount::ManaValue(Objects::Those) if self.changes_by_a_card_shown_at_random() => {
                "the revealed card's mana value".to_owned()
            }
            Amount::ManaValue(Objects::Those) if self.discarded == Some(false) => {
                self.discarded_mana_value()
            }
            // "If it's a creature card, you lose life equal to its mana value."
            Amount::ManaValue(Objects::ExiledWithThis) if self.searches_into_exile() => {
                "its mana value".to_owned()
            }
            Amount::ManaValue(Objects::ExiledWithThis) if self.exiles_one_card() => {
                "the exiled card's mana value".to_owned()
            }
            // A craft card's ability, after the card that was exiled to craft it.
            Amount::ManaValue(Objects::ExiledWithThis) if self.crafted => {
                "the mana value of the exiled card used to craft it".to_owned()
            }
            Amount::ManaValue(Objects::Paid(crate::CostAction::Discard)) if self.discards_x() => {
                "the total mana value of the discarded cards".to_owned()
            }
            Amount::ManaValue(objects) => {
                format!("{} mana value", self.objects_possessive(objects))
            }
            Amount::ColorsOf(objects) => {
                format!("the number of colors of {}", self.objects(objects))
            }
            Amount::ChosenColorsOf(objects) => {
                format!(
                    "the number of the chosen colors {} is",
                    self.objects(objects)
                )
            }
            Amount::TotalToxic(objects) => {
                format!("{} total toxic value", self.objects_possessive(objects))
            }
            Amount::StickerTotal { on, toughness } => self.sticker_total(*on, toughness),
            Amount::CreatureTypesOf(objects) => {
                format!("the number of creature types of {}", self.objects(objects))
            }
            Amount::NotedTypes(objects) => format!(
                "the number of creature types noted for {}",
                self.objects(objects)
            ),
            Amount::NameStickers { on, metric } => self.number_on_stickers(on, metric),
            Amount::TypeWordCount(objects) => format!(
                "the number of supertypes, card types, and subtypes {} has",
                self.objects(objects)
            ),
            Amount::GenericInCost(objects) => self.generic_mana(objects),
            Amount::AtMost(most, of) => {
                format!("{}, to a maximum of {most}", self.amount(*of))
            }
            // Of several permanents, "the number of +1/+1 counters on lands you control".
            Amount::Counters(objects @ (Objects::All { .. } | Objects::InZoneOf { .. }), kind) => {
                let on = if self.says_among() { "among" } else { "on" };
                format!(
                    "the number of {} counters {on} {}",
                    kind.name(),
                    self.counted_objects(objects)
                )
            }
            // "Remove all charge counters from this artifact: it deals damage equal to the
            // number of charge counters on it": the object the sentence has named is "it".
            Amount::Counters(objects, kind) => {
                let on = if objects == Objects::This && self.this_named.get() {
                    self.naming(objects, "it".to_owned())
                } else {
                    self.objects(objects)
                };
                format!("the number of {} counters on {on}", kind.name())
            }
            // "The number of counters among creatures you control".
            Amount::AllCounters(objects @ (Objects::All { .. } | Objects::InZoneOf { .. })) => {
                format!(
                    "the number of counters among {}",
                    self.counted_objects(*objects)
                )
            }
            Amount::AllCounters(objects) => {
                format!("the number of counters on {}", self.objects(*objects))
            }
            Amount::PlayerCounters(Players::You, CounterKind::Energy) => {
                "the amount of {E} you have".to_owned()
            }
            Amount::PlayerCounters(Players::You, kind) => {
                format!("the number of {} counters you have", kind.name())
            }
            Amount::PlayerCounters(players, kind) => {
                format!(
                    "the number of {} {} counters",
                    self.possessive(players),
                    kind.name()
                )
            }
            Amount::Life(players) => format!("{} life total", self.possessive(players)),
            Amount::Speed(_) | Amount::CompletedDungeonsDistinct(_) => self.marked(amount),
            Amount::LifeAsTurnBegan(players) => {
                format!("{} life total as the turn began", self.possessive(players))
            }
            Amount::UntappedLandsAsTurnBegan(players) => format!(
                "the number of untapped lands {} controlled at the beginning of this turn",
                self.player(players)
            ),
            Amount::LandsPlayedThisTurn(players) => format!(
                "the number of lands {} played this turn",
                self.player(players)
            ),
            Amount::PlayerCount(players) => self.player_count(players),
            Amount::PlayersLost => "the number of players who have lost the game".to_owned(),
            Amount::RemovedFromDraft(card) => {
                format!("the number of cards you removed from the draft with cards named {card}")
            }
            Amount::HighestNotedInDraft(card) => {
                format!("the highest number you noted for cards named {card}")
            }
            Amount::NotedLifeTotal(objects) => {
                format!("the last noted life total for {}", self.objects(objects))
            }
            Amount::Paid(PaidAmount::LifePaidToActivate(_)) => "that much life".to_owned(),
            Amount::Paid(PaidAmount::EntryLifePaid(objects)) => {
                format!("the life paid as {} entered", self.objects(objects))
            }
            Amount::CommanderCasts(players) => {
                format!("the number of times {}", self.has_cast_commander(players))
            }
            Amount::GreatestCommanderManaValue(players) => format!(
                "the greatest mana value among {} commanders",
                self.possessive(players)
            ),
            Amount::CastsOfCommander(_) => {
                "the number of times it's been cast from the command zone this game".to_owned()
            }
            Amount::IdentityColors(players) => format!(
                "the number of colors in {} commanders' color identity",
                self.possessive(players)
            ),
            Amount::StartingLife(players) => {
                format!("{} starting life total", self.possessive(players))
            }
            Amount::Tally(players, tally, span) => self.tally_amount(players, tally, span),
            Amount::Most(players, inner) | Amount::Fewest(players, inner) => {
                self.among_players(amount, players, *inner)
            }
            Amount::PlayersWho(Players::EachOpponent, crate::Condition::All([])) => {
                "the number of opponents you have".to_owned()
            }
            Amount::PlayersWithMore(players, amount) => {
                let (_, plural) = self.players_with_more(players, 1, *amount);
                format!("the number of {plural}")
            }
            Amount::PlayersWithAtLeastMore(players, by, amount) => {
                let (_, plural) = self.players_with_more(players, by, *amount);
                format!("the number of {plural}")
            }
            Amount::PlayersWho(players, condition) => {
                let (_, plural) = self.players_who(players, *condition);
                format!("the number of {plural}")
            }
            Amount::Devotion { players, colors } => self.devotion(players, colors),
            Amount::ManaSymbols { objects, colors } => self.mana_symbols(objects, colors),
            Amount::If { .. } => self.amount_if(amount),
        }
    }
}

/// `filter` without "untapped", which a permanent already sacrificed is not called.
fn untapped_aside(filter: Filter) -> Filter {
    match filter {
        Filter::All(&[kind, Filter::Not(&Filter::Tapped)]) => kind,
        other => other,
    }
}
