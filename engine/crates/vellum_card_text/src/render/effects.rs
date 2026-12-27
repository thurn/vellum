//! One template per [`Effect`] ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)):
//! "The controller of the spell or ability follows its instructions in the order written."
//!
//! [`Ctx::effect`] names every instruction once and hands it to the template for its kind:
//! nested ones here, moves (`moves.rs`, `zones.rs`), resources (`resources.rs`), permissions
//! (`permissions.rs`), copies (`copies.rs`), continuous effects (`modify.rs`), damage
//! (`prevention.rs`), and turns (`phases.rs`).

use super::words::duration_suffix;
use super::{Ctx, conditions::time_of_day};
use crate::counter::CounterKind;
use crate::effect::{Amount, Effect, Objects, Players, Taken};
use crate::filter::Filter;
use crate::trigger::{Dealing, DealtTo, TriggerEvent};
use choose::YOU_CHOOSE;

mod changed;
pub(in crate::render) mod choose;
mod control;
mod may;
mod payments;
mod repeat;
mod unless;
mod values;

pub(super) use changed::says_nothing;

impl Ctx {
    #[allow(clippy::too_many_lines)] // One exhaustive match, a line or two per instruction.
    pub(super) fn effect_clauses(&mut self, effect: &Effect) -> Vec<String> {
        let dealt_damage_before = std::mem::take(&mut self.dealt_damage_this_way);
        if matches!(effect, Effect::Sequence(_) | Effect::ExiledInstead { .. })
            || super::rules::requirements::makes_those_attack(effect)
        {
            self.dealt_damage_this_way = dealt_damage_before;
        }
        match *effect {
            // A card says only the choice before a `ChooseFor`: "Choose a creature card".
            Effect::MarkAbilityUsed | Effect::ChooseFor(_) => Vec::new(),
            Effect::Keyword(keyword) => self.keyword_effect(keyword),
            Effect::OnStack(instruction) => self.on_stack(instruction),
            Effect::Proliferate => vec!["proliferate".to_owned()],
            Effect::LoseLifeUnlessEach {
                players,
                times,
                life,
                cost,
            } => vec![self.lose_unless_each(players, *times, life, cost)],
            Effect::ItBecomes(time) => vec![format!("it becomes {}", time_of_day(time))],
            Effect::ChangeSpeed { player, by } => vec![self.speed_change(player, by)],
            // Instructions that hold others.
            Effect::Sequence(effects) => self.sequence_bounding_x(effects),
            Effect::If {
                condition,
                then,
                otherwise,
            } => self.conditional(condition, then, otherwise, None),
            Effect::May { player, effect } => self.may(player, effect),
            Effect::Unless { .. } | Effect::UnlessAny { .. } => self.unless_form(effect),
            Effect::EachMayPay {
                players,
                cost,
                then_unpaid,
            } => self.each_may_pay(players, cost, then_unpaid),
            Effect::ForEachPlayer { .. } => self.each_player(effect),
            Effect::ForEachObject { objects, effect } => self.for_each_object(objects, effect),
            Effect::ForEachColor(body) => self.for_each_color(body),
            Effect::OneOf(effects) => self.one_of_instructions(effects),
            Effect::Repeat { player, body, stop } => self.repeat(player, body, stop),
            Effect::Choose {
                player,
                among,
                optional,
                ..
            } => self.choose(player, among, optional),
            Effect::ChooseCards {
                player,
                among,
                count,
                limit,
                prompt,
            } => self.choose_cards(player, among, count, (limit, prompt)),
            Effect::ChooseValue {
                player,
                kind,
                among,
            } => vec![self.choose_value_noting_type(player, kind, among)],
            Effect::Choice(choice) => vec![self.choice(&choice)],
            Effect::ChooseAtRandom(among) => self.choose_at_random(among),
            Effect::ChooseRandomUpTo { among, count } => self.choose_randoms(among, count),
            Effect::WithSavedCount(count, body) => self.with_saved_count(*count, body),
            // Spells on the stack.
            Effect::Counter(spells) => vec![self.counters_target(spells)],
            Effect::CounterInto { spells, zone } => self.counter_into(spells, zone),
            Effect::CopySpell {
                spells,
                count,
                except,
                new_targets,
                controller,
            } => self.copy_spell(spells, count, except, new_targets, controller),
            // "Regenerate each creature you control": each gets its own shield.
            Effect::Regenerate(objects @ Objects::All { .. }) => {
                vec![format!("regenerate {}", self.each_of(objects))]
            }
            Effect::Regenerate(objects) => {
                vec![self.acts(("regenerate", "regenerates"), objects, "")]
            }
            Effect::Tap(objects) => vec![self.tap(objects)],
            Effect::Untap(objects) => vec![self.acts(("untap", "untaps"), objects, "")],
            Effect::PhaseOut(objects) => vec![self.phase_out(objects)],
            Effect::PhaseOutUntilThisLeaves(objects) => {
                let clause = self.phase_out(objects);
                vec![format!(
                    "{clause} until {} leaves the battlefield",
                    self.this
                )]
            }
            Effect::SkipNextUntap(objects) => vec![self.skip_next_untap(objects)],
            Effect::Unattach(objects) => vec![format!("unattach {}", self.objects(objects))],
            Effect::ExiledInstead { objects, of } => vec![self.exiled_instead(objects, of)],
            Effect::Goad(objects @ Objects::All { .. }) => {
                vec![format!("goad {}", self.each_of(objects))]
            }
            Effect::Goad(objects) => vec![self.goad(objects)],
            Effect::SetPrepared { objects, prepared } => {
                vec![self.set_prepared(objects, prepared)]
            }
            Effect::Attach { objects, to } => {
                let host = self.attach_host(to);
                let rest = format!("{} to {host}", super::attached::attached_from(objects));
                vec![self.acts(("attach", "attaches"), objects, &rest)]
            }
            Effect::EquipPlaneswalker(to) => vec![self.equips_planeswalker(to)],
            Effect::ExchangeControl(first, second) => vec![self.exchange_control(first, second)],
            Effect::ExchangeLife { with } => vec![self.life_exchange(with)],
            Effect::ExchangeLifeAndPower { player, object } => {
                vec![self.life_and_stat_exchange(player, object, "power")]
            }
            Effect::ExchangeLifeAndToughness { player, object } => {
                vec![self.life_and_stat_exchange(player, object, "toughness")]
            }
            Effect::ExchangeLifeBetween(players) => vec![self.life_exchange_between(players)],
            Effect::DealDamageSplit { .. } | Effect::DamageTargetAndCreatures { .. } => {
                self.any_split(effect)
            }
            Effect::DealDamageFromExcess { from, to, amount } => {
                let mut clauses = self.effect_clauses(&Effect::DealDamageFrom { from, to, amount });
                clauses.push(
                    "excess damage is dealt to that creature's controller instead".to_owned(),
                );
                clauses
            }
            Effect::DealDamageFrom { from, to, amount } => {
                let plural = self.is_plural(from);
                // "It deals that much damage" after a damage trigger naming the creature.
                let subject = if matches!(from, Objects::TriggeredOn | Objects::Carried)
                    && self.trigger.is_some_and(|trigger| {
                        matches!(
                            trigger.event,
                            crate::TriggerEvent::IsDealtDamage { .. }
                                | crate::TriggerEvent::IsDealtDamageAtLeast(_)
                        )
                    }) {
                    self.naming(from, "it".to_owned())
                } else {
                    self.objects(from)
                };
                let verb = if plural { "each deal" } else { "deals" };
                let damage = if amount == Amount::Power(from) {
                    let whose = self.naming(from, if plural { "their" } else { "its" }.to_owned());
                    format!("damage equal to {whose} power")
                } else {
                    self.quantity(amount, "damage")
                };
                if *to == crate::Recipients::Permanents(from)
                    && amount == Amount::Power(from)
                    && !plural
                {
                    return vec![format!(
                        "{subject} {verb} damage to itself equal to its power"
                    )];
                }
                vec![format!(
                    "{subject} {verb} {damage} to {}",
                    self.recipients(*to)
                )]
            }
            Effect::DealDamageToThemselves(objects) => vec![self.damage_to_themselves(objects)],
            Effect::Fight(first, second) => {
                // A target "choose" named is "that creature"; "may have" precedes the verb.
                let named = self.note_fought(first, second);
                let second = if named {
                    "that creature".to_owned()
                } else {
                    self.objects(second)
                };
                let verb = if self.may { "fight" } else { "fights" };
                vec![format!("{} {verb} {second}", self.objects(first))]
            }
            Effect::Transform(objects) => vec![self.acts(("transform", "transforms"), objects, "")],
            // "Them" are this object and its partner, which the ability's condition named.
            Effect::Meld(_) => vec![self.meld_text()],
            Effect::MeldAttacking(_) => vec![
                self.meld_text(),
                "it enters tapped and attacking".to_owned(),
            ],
            Effect::Flip(objects) => vec![self.acts(("flip", "flips"), objects, "")],
            Effect::TurnFaceUp(objects) => {
                vec![self.acts(("turn", "turns"), objects, " face up")]
            }
            Effect::TurnFaceDown(objects) => {
                vec![self.acts(("turn", "turns"), objects, " face down")]
            }
            Effect::Doors { rooms, how } => self.doors(rooms, how),
            Effect::Explore(objects) => {
                let verb = if self.is_plural(objects) {
                    "explore"
                } else {
                    "explores"
                };
                vec![format!("{} {verb}", self.objects(objects))]
            }
            // The reminder text of mutate, which no card prints as a line of its own.
            Effect::Mutate(objects) => vec![format!(
                "put this spell over or under {}. They mutate into the creature on top plus all \
                 abilities from under it",
                self.objects(objects)
            )],
            // Moves by what happens to an object.
            Effect::Destroy {
                objects,
                regeneration,
            } => {
                let clauses = self.destroy(objects, regeneration);
                self.note_destroyed(objects);
                clauses
            }
            Effect::Exile(objects) | Effect::ExileLinked(objects) => self.exile_clauses(objects),
            Effect::ExileUntilThisLeaves(objects) => {
                let until = format!(" until {} leaves the battlefield", self.this);
                vec![self.acts(("exile", "exiles"), objects, &until)]
            }
            // "That creature's controller sacrifices it": a delayed ability's permanent may be
            // another player's, who sacrifices it. CR 701.21a: "To sacrifice a permanent, its
            // controller moves it from the battlefield directly to its owner's graveyard."
            Effect::Sacrifice(Objects::Carried) => {
                vec![format!(
                    "that {}'s controller sacrifices it",
                    self.carried_noun()
                )]
            }
            Effect::Sacrifice(Objects::Other(&Objects::All {
                zone: crate::Zone::Battlefield,
                filter,
            })) => vec![self.each_sacrifices_others(filter)],
            Effect::Sacrifice(objects) => {
                self.sacrificed_this = objects == Objects::This;
                vec![self.acts(("sacrifice", "sacrifices"), objects, "")]
            }
            // "Each player sacrifices two creatures of their choice", but "you sacrifice two lands".
            Effect::SacrificeChosen {
                player,
                filter,
                count,
                distinct_types,
                other,
            } => {
                self.sacrificers = Some(player);
                self.sacrifice_chosen(player, filter, count, distinct_types, other)
            }
            Effect::KeepByPowerSacrificeRest {
                players,
                among,
                limit,
            } => {
                vec![self.keep_by_power(players, among, limit)]
            }
            Effect::KeepByTypeSacrificeRest {
                players,
                among,
                types,
                chosen_by_you,
            } => {
                let mut clauses = vec![self.keep_by_type(players, among, types)];
                if chosen_by_you {
                    clauses.push(YOU_CHOOSE.to_string());
                }
                clauses
            }
            Effect::ReturnToHand(objects) => self.return_to_hand(objects),
            Effect::PutIntoGraveyard(objects) => self.put_into_graveyard(objects),
            Effect::ReturnToBattlefield(Objects::ExceptThose(&Objects::All {
                zone: crate::Zone::Graveyard,
                filter,
            })) => vec![self.each_returns_the_rest(filter)],
            Effect::ReturnToBattlefield(objects) => {
                self.return_to_battlefield(objects, false, None)
            }
            Effect::ReturnTransformed {
                cards,
                tapped,
                under,
                counters,
            } => self.return_transformed(cards, tapped, under, counters),
            Effect::ReturnTransformedAttached(how) => self.return_transformed_attached(how),
            Effect::Search {
                player,
                filter,
                count,
                found,
            } => self.search(player, filter, count, found),
            Effect::SearchZones {
                searcher,
                owner,
                zones,
                filter,
                count,
                found,
                either,
            } => self.search_zones(searcher, *owner, zones, filter, count, found, either),
            Effect::Wish { filter } => self.wish(filter),
            Effect::Bring(bring) => self.bring(&bring),
            // Moves by where an object goes, and looks at hidden cards.
            Effect::PutOntoBattlefield(onto) => self
                .additional_counters_if(onto)
                .unwrap_or_else(|| vec![self.put_onto(onto)]),
            Effect::PutOntoAttached { put, host } => vec![self.put_onto_attached(put, host)],
            Effect::PutIntoLibrary { objects, position } => {
                self.put_into_library(objects, position)
            }
            Effect::PutBack { player, count } => self.put_from_hand(player, Some(count)),
            Effect::PutAnyOnBottom { player } => self.put_from_hand(player, None),
            Effect::ExchangeZones(exchange) => vec![self.exchange_zones(exchange)],
            Effect::Shuffle { player } => vec![self.shuffle_clause(player)],
            // "Choose target artifact or enchantment. Its owner shuffles it into their
            // library."
            Effect::ShuffleInto {
                player: Players::OwnerOf(owned),
                cards: cards @ Objects::Target(spec),
            } if owned == cards
                && (self.wording).is_some_and(|wording| wording.names_owner_shuffling())
                && (self.targets.get(spec.index()))
                    .is_some_and(|target| target.kind == crate::TargetKind::Permanent) =>
            {
                let what = self.objects(cards);
                self.other_subject = true;
                let shuffles = "its owner shuffles it into their library".to_owned();
                if what == "it" {
                    vec![shuffles]
                } else {
                    vec![format!("choose {what}"), shuffles]
                }
            }
            // "Shuffle Green Sun's Zenith into its owner's library": the card is the one the
            // player is the owner of, so the clause names the owner after the card.
            Effect::ShuffleInto {
                player: Players::OwnerOf(owned),
                cards,
            } if owned == cards => {
                // A card's own triggered ability that works from the graveyard has already
                // named the card in its trigger, so the effect says "it" (Dread: "When Dread
                // is put into a graveyard from anywhere, shuffle it into its owner's library").
                let card = if cards == Objects::This && self.in_graveyard {
                    self.naming(cards, "it".to_owned())
                } else {
                    self.objects(cards)
                };
                let into = if matches!(cards, Objects::And(..)) {
                    "their owners' libraries"
                } else {
                    "its owner's library"
                };
                vec![format!("shuffle {card} into {into}")]
            }
            // "Shuffle all nonland cards from your graveyard into your library."
            Effect::ShuffleInto {
                player,
                cards:
                    Objects::InZoneOf {
                        zone: crate::Zone::Graveyard,
                        players,
                        filter,
                    },
            } if filter != Filter::Any && *players == player => {
                let whose = self.possessive(player);
                self.shuffled_this_way = Some(format!(
                    "the number of cards shuffled into {whose} library this way"
                ));
                vec![self.clause(player, ("shuffle", "shuffles"), |c| {
                    let kind = super::filters::Kind::Card(None);
                    let cards = c.noun(filter, kind).plural(kind);
                    format!("all {cards} from {whose} graveyard into {whose} library")
                })]
            }
            Effect::ShuffleInto { player, cards } => {
                vec![self.clause(player, ("shuffle", "shuffles"), |c| {
                    let cards =
                        c.objects(cards)
                            .replacen(" in your graveyard", " from your graveyard", 1);
                    format!("{cards} into {} library", c.possessive(player))
                })]
            }
            Effect::ShuffleTogether { players, cards } => self.shuffle_together(players, cards),
            Effect::ExileUntil {
                player,
                matching,
                when_found,
            } => self.exile_until_clauses(player, matching, when_found),
            Effect::Discover {
                player,
                value,
                then,
            } => self.discover(player, value, then),
            Effect::RevealUntil {
                player,
                filter,
                then: None,
            } => vec![self.reveal_until(player, filter, 1)],
            Effect::RevealUntil {
                player,
                filter,
                then: Some(then),
            } => self.reveal_until_then(player, filter, *then, None),
            Effect::RevealUntilCounted {
                player,
                filter,
                count,
                then,
            } => self.reveal_until_then(player, filter, *then, Some(count)),
            Effect::Dig {
                player,
                library,
                look,
                take: Taken::FaceDown(n),
                rest,
                ..
            } => self.dig_face_down(player, library, look, n, rest),
            Effect::Dig {
                player,
                library,
                look,
                take,
                top,
                top_optional,
                rest,
            } => self.dig(player, library, look, take, top, top_optional, rest),
            Effect::Fateseal {
                player,
                library,
                count,
            } => self.fateseal(player, library, count),
            Effect::LookAt { player, cards } => vec![self.look_at_clause(player, cards)],
            // "Target opponent reveals their hand", as Fertile Imagination says.
            Effect::Reveal(Objects::InZoneOf {
                zone: crate::ids::Zone::Hand,
                players,
                filter: crate::Filter::Any,
            }) => vec![self.clause(*players, ("reveal", "reveals"), |c| {
                format!("{} hand", c.possessive(*players))
            })],
            Effect::Reveal(objects) => {
                self.revealed_yours |= matches!(
                    objects,
                    Objects::LibraryTop {
                        players: Players::You,
                        ..
                    }
                );
                vec![self.acts(("reveal", "reveals"), objects, "")]
            }
            Effect::ManifestDread(player) => {
                vec![
                    self.clause(player, ("manifest dread", "manifests dread"), |_| {
                        String::new()
                    }),
                ]
            }
            Effect::Manifest(manifest) => vec![self.turned_face_down(manifest)],
            Effect::Amass {
                player,
                army,
                count,
            } => {
                let subtype = super::words::plural(army.subtype.read(&self.words).name());
                self.amassed = true;
                vec![self.clause(player, ("amass", "amasses"), |c| {
                    if matches!(count, Amount::Fixed(_) | Amount::X) {
                        format!("{subtype} {}", c.amount(count))
                    } else {
                        format!("{subtype} X, where X is {}", c.amount(count))
                    }
                })]
            }
            Effect::Airbend(objects) => vec![self.acts(("airbend", "airbends"), objects, "")],
            // The keyword action alone: the land it targets is said only by its reminder text.
            // A later instruction about the target says "that land", not "target land" again.
            Effect::Earthbend { target, count } => {
                if let Objects::Target(n) = target {
                    let _said = self.target(n);
                }
                vec![format!("earthbend {}", self.amount(count))]
            }
            // What a player gets, loses or counts out.
            Effect::Draw { player, count } => vec![self.draw(player, count)],
            Effect::Discard { player, count } => {
                if matches!(player, Players::EachPlayer | Players::EachOpponent) {
                    self.sacrificers = Some(player);
                }
                self.discard(player, count)
            }
            Effect::DiscardCards(cards) => vec![self.discard_named(cards, None)],
            Effect::DiscardUpTo { player, count } => self.discard_up_to(player, count),
            Effect::DiscardAtRandom { player, count } => self.discard_at_random(player, count),
            Effect::Mill {
                player,
                count:
                    Amount::Half {
                        of:
                            &Amount::Count(&Objects::InZoneOf {
                                zone: crate::Zone::Library,
                                players,
                                filter: Filter::Any,
                            }),
                        round_up,
                    },
            } if *players == player => {
                let direction = if round_up { "up" } else { "down" };
                // The subject names a target first, so the library is "their".
                let whose = if player == Players::You {
                    "your"
                } else {
                    "their"
                };
                vec![self.clause(player, ("mill", "mills"), |_| {
                    format!("half {whose} library, rounded {direction}")
                })]
            }
            Effect::Mill { player, count } => {
                // Once the trigger named the damaged player, the mill says who puts cards away.
                self.state_you |= player == Players::You
                    && self.trigger.is_some_and(|trigger| {
                        matches!(
                            trigger.event,
                            TriggerEvent::DealsDamage {
                                dealing: Dealing::Combat,
                                to: DealtTo::Player,
                                ..
                            }
                        )
                    });
                let clause = self.cards(player, ("mill", "mills"), count);
                self.note_milled(player);
                self.lost_this_way = None;
                self.destroyed_this_way = None;
                vec![clause]
            }
            Effect::Scry { player, count } => {
                vec![self.clause(player, ("scry", "scries"), |c| c.number_or_x(count))]
            }
            Effect::Surveil { player, count } => {
                self.done_this_way = Some("put into your graveyard");
                let clause = self.clause(player, ("surveil", "surveils"), |c| c.number_or_x(count));
                vec![match (player, count) {
                    (Players::You, Amount::Fixed(1)) => format!(
                        "{clause}. (Look at the top card of your library. You may put it into your graveyard.)"
                    ),
                    (Players::You, Amount::Fixed(n @ 2..)) => format!(
                        "{clause}. (Look at the top {} cards of your library, then put any number of \
                         them into your graveyard and the rest on top of your library in any order.)",
                        super::words::number(n)
                    ),
                    _ => clause,
                }]
            }
            Effect::FlipCoin(player) => {
                vec![self.clause(player, ("flip", "flips"), |_| "a coin".to_owned())]
            }
            Effect::Throw(throw) => self.throw(throw),
            Effect::RollDie(roll) => vec![self.roll_die(roll)],
            Effect::RollAgain => {
                vec![self.clause(Players::You, ("roll", "rolls"), |_| "again".to_owned())]
            }
            Effect::GainLife { player, amount } => vec![self.gain_life(player, amount)],
            Effect::LoseLife { player, amount } => vec![self.lose_life(player, amount)],
            Effect::NoteLifeTotal(player) => {
                vec![format!("note {} life total", self.possessive(player))]
            }
            Effect::SetLife { player, to } => vec![self.set_life(player, to)],
            // "Create two tapped 4/4 green Beast creature tokens", "... that are attacking".
            Effect::CreateTokens {
                player,
                token,
                count,
                arrival,
            } => vec![self.create_tokens(player, token, count, arrival)],
            Effect::CreateSizedTokens(sized) => vec![self.create_sized_tokens(sized)],
            Effect::CreateTokensWithCounters(made) => vec![self.create_countered_tokens(made)],
            Effect::CreateTokensBlocking(made) => vec![self.create_blocking_tokens(made)],
            Effect::AddRandomMissingCounter { objects, kinds } => {
                self.add_random_missing_counter(objects, kinds)
            }
            Effect::AddCounterOfChoice { objects, kinds } => {
                self.add_counter_of_choice(objects, kinds)
            }
            Effect::AddCounters {
                kind,
                count: crate::Amount::Divided { spec, total },
                ..
            } => self.distribute_counters(kind, spec, total),
            Effect::AddCounters {
                objects,
                kind,
                count,
            } => {
                let said = values::on_each_of(objects, self.counters(objects, kind, count, true));
                // "Put a +1/+1 counter on each other creature you control. They gain flying."
                if let Objects::Other(Objects::All { .. }) = objects {
                    self.plural = true;
                }
                said
            }
            Effect::DistributeCounters {
                objects,
                kind,
                count,
            } => self.distribute_among(objects, kind, crate::Amount::Fixed(count)),
            Effect::DistributeCountersBy {
                objects,
                kind,
                count,
            } => self.distribute_among(objects, kind, count),
            Effect::MayCastUpTo {
                player,
                cards,
                terms,
                max,
            } => self.cast_up_to(player, cards, *terms, max),
            Effect::AddPlayerCounters {
                player,
                kind,
                count,
            } => vec![
                self.stated(player, ("get", "gets"), |c| match (kind, count) {
                    (_, crate::Amount::Fixed(n)) => super::counter_payment(kind, n),
                    // "You get that many {E}", of the number that set off the ability.
                    (CounterKind::Energy, crate::Amount::Carried) if c.carried_as.is_none() => {
                        "that many {E}".to_owned()
                    }
                    // "You get X {E}", and "an amount of {E} equal to" any other number.
                    (CounterKind::Energy, crate::Amount::X) => "X {E}".to_owned(),
                    (CounterKind::Energy, count) => c.energy_counted(count),
                    _ => c.quantity(count, &format!("{} counters", kind.name())),
                }),
            ],
            Effect::MayPayAnyCounters { player, kind } => self.pay_any_counters(player, kind),
            Effect::MayPayAnyLife { player } => self.pay_any_life(player),
            Effect::MayPayUpTo { player, cost, most } => self.pay_up_to(player, cost, most),
            Effect::MayPayAnyTimes { player, cost } => self.pay_any_times(player, cost.mana),
            Effect::MayPay { player, cost } => self.offered_payment(player, cost),
            Effect::MayPayBoundedX { player, cost, .. } => {
                self.offered_payment(player, crate::Cost::mana(cost))
            }
            Effect::RemoveCounters { .. } | Effect::RemovePlayerCounters { .. } => {
                self.remove_counters(effect)
            }
            Effect::RemoveAllCounters(objects) => self.remove_all_counters(objects),
            Effect::RemoveAllCountersFrom(from) => self.remove_all_counters_from(from),
            Effect::DoubleCounters { objects, kind } => self.double_counters(objects, kind),
            Effect::MoveCounter { kind, from, to } => self.move_counter(kind, from, to),
            Effect::MoveOneOfEachMissingCounter { from, to } => {
                self.move_one_of_each_missing_counter(from, to)
            }
            Effect::MoveSomeCounters { from, to } => self.move_some_counters(from, to),
            Effect::AddCountersToBoth {
                first,
                second,
                kind,
                count,
            } => self.counters_to_both(first, second, kind, count),
            Effect::AddCounterKinds { objects, kinds } => self.counter_kinds(objects, kinds),
            Effect::PutCountersOf { from, to } => self.put_counters_of(from, to),
            Effect::PutOneOfEachTriggeredCounterKind(to) => self.put_triggered_kinds(to),
            Effect::AddCountersUpTo {
                objects,
                kind,
                most,
            } => self.counters_up_to(objects, kind, most),
            Effect::EntersWithAdditional {
                spells,
                kind,
                count,
            } => self.enters_with_additional(spells, kind, count),
            Effect::Monstrosity(count) => vec![format!("monstrosity {}", self.amount(count))],
            Effect::Adapt(n) => vec![format!("adapt {n}")],
            Effect::AddMana { player, mana } => self.add_mana(player, mana),
            Effect::AddProduct { player } => self.add_product(player),
            Effect::AddManaOfKind {
                player,
                kind,
                amount,
                spent_only,
            } => self.add_restricted_mana(player, kind, amount, spent_only),
            Effect::AddManaKept {
                player,
                color,
                amount,
                until,
            } => self.add_mana_kept(player, color, amount, until),
            Effect::AddManaKeptRestricted {
                player,
                color,
                amount,
                until,
                spent_only,
            } => self.add_mana_kept_restricted(player, color, amount, until, spent_only),
            Effect::AddManaOfOneColor {
                player,
                amount,
                terms,
            } => self.add_mana_of_one_color(player, amount, terms),
            Effect::AddManaTwoColors(mana) => self.add_two_colors(mana),
            Effect::AddManaInAnyCombination { .. }
            | Effect::AddRestrictedManaInAnyCombination { .. } => self.add_combination(*effect),
            Effect::AddManaInAnyCombinationOf(mana) => self.add_mana_in_colors_of(mana),
            Effect::AddManaKeptInColors(mana) => self.add_mana_kept_in_colors(mana),
            Effect::UntapUpTo {
                player,
                count,
                permanents,
            } => self.untap_up_to(player, count, permanents),
            Effect::DealDamage { to, amount } => self.damage_this_way(to, amount),
            Effect::DealDamageExcess { to, amount } => self.deal_excess_damage(to, amount),
            Effect::DealDamageUnpreventable { to, amount } => {
                self.deal_unpreventable_damage(to, amount)
            }
            Effect::PreventDamage {
                to,
                prevention,
                from,
                side,
                combat_only,
                then,
            } => {
                let prevented = self.prevention(to, prevention, from, side, combat_only);
                let mut clauses = vec![prevented];
                clauses.extend(then.into_iter().flat_map(|then| self.when_prevented(then)));
                clauses
            }
            // Copies.
            Effect::CreateCopies {
                player,
                of,
                count,
                except,
                arrival,
            } => self.create_copies(player, of, count, except, *arrival),
            Effect::BecomeCopy {
                objects,
                of,
                except,
                duration,
            } => vec![self.become_copy(objects, of, except, duration)],
            // Continuous effects, permissions and rule changes.
            Effect::ModifyByChoice(by) => vec![self.modify_by_choice(&by)],
            Effect::Modify {
                objects,
                modifications,
                duration,
            } => self.modified(objects, modifications, duration),
            Effect::ChangeText {
                objects,
                words,
                duration,
            } => vec![format!(
                "change the text of {} by replacing all instances of {}{}",
                self.objects(objects),
                words.phrase(),
                duration_suffix(duration, &self.this)
            )],
            Effect::ChangeRule { rule, duration } => self.change_rule(rule, duration),
            Effect::ChangeMana { change, duration } => self.change_mana(change, duration),
            Effect::ReplaceDamage {
                matching,
                rewrite,
                duration,
            } => vec![self.lasting_damage(matching, rewrite, duration)],
            Effect::ReplaceNextDraw { player, instead } => self.next_draw(player, instead),
            Effect::ReplaceUntil {
                replacement,
                duration,
            } => vec![self.lasting_replacement(replacement, duration)],
            Effect::GainGraveyardCast { objects, keyword } => {
                self.gain_graveyard_cast(objects, keyword)
            }
            Effect::GrantCardAbility(grant) => self.grant_card_ability(grant),
            Effect::PermitCast {
                player,
                cards,
                duration,
                terms,
            } => Self::play_those_under_yours(player, cards, duration, terms)
                .unwrap_or_else(|| self.permit_cast(player, cards, duration, terms)),
            Effect::PermitCastFreeFor {
                player,
                cards,
                duration,
                terms,
                free_for,
            } => self.permit_play_free_for(player, cards, duration, *terms, *free_for),
            Effect::MayCast {
                player,
                card,
                instead: Some(by),
                ..
            } => self.cast_by(player, card, by),
            Effect::MayCast {
                player,
                card,
                terms,
                free_below,
                copy,
                face,
                within_x,
                any_number,
                instead: None,
            } => self.may_cast(
                player, card, *terms, free_below, copy, face, within_x, any_number,
            ),
            // Turns, later events and the game.
            Effect::Delay {
                ability, object, ..
            } => self.delay(ability, object, None),
            Effect::GrantTrigger { ability, player } => self.grant_trigger(ability, player),
            Effect::Reflexive {
                condition,
                ability,
                carrying,
                object,
            } => self.reflexive_with(condition, ability, carrying, object),
            Effect::GetEmblem { player, emblem } => self.get_emblem(player, emblem),
            Effect::WinGame(player) => {
                vec![self.stated(player, ("win", "wins"), |_| "the game".to_owned())]
            }
            Effect::LoseGame(player) => {
                vec![self.stated(player, ("lose", "loses"), |_| "the game".to_owned())]
            }
            Effect::FirstWilling(who, yes, no) => self.first_willing(who, yes, no),
            Effect::TakeDesignation {
                player,
                designation,
            } => {
                let (verb, words) = super::conditions::taking(designation);
                vec![self.stated(player, verb, |_| words.to_owned())]
            }
            Effect::RingTempts(player) => {
                vec![format!("the Ring tempts {}", self.player(player))]
            }
            Effect::Venture { player } => self.ventures(player, false),
            Effect::VentureIntoUndercity { player } => self.ventures(player, true),
            Effect::AdditionalStep(step) => super::phases::additional_step(step),
            Effect::AdditionalStepPhases(step, n) => self.additional_step_phases(step, *n),
            Effect::AdditionalPhases { .. } => self.added_phases(effect),
            Effect::EndTurn | Effect::RestartGame { .. } => self.end_or_restart(effect),
            // The keyword line says the whole ability; this is its reminder's effect.
            Effect::CumulativeUpkeep => vec![
                format!("put an age counter on {}", self.this),
                "then sacrifice it unless you pay its upkeep cost for each age counter on it"
                    .to_owned(),
            ],
            Effect::ExtraTurn(player, ability) => self.extra_turn(player, ability),
            Effect::ControlPlayer(player, span) => self.control_player(player, span),
            Effect::Subgame => vec![
                "players play a Magic subgame, using their libraries as their decks".to_owned(),
            ],
        }
    }
}
