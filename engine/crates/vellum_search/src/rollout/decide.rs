//! The rollout policy's answer to a decision: one arm per decision kind.

use super::*;
use crate::bounded::Quantity as _;
use vellum_engine::card::DamageInstruction;

impl RolloutPolicy {
    /// The rules' answer to `d`, its scores made a choice by `pick`. The policy picks
    /// one answer directly for yes/no decisions and numbers, even in a softmax rollout.
    pub(super) fn decide_by<L: Layout>(
        &self,
        t: &GameTable,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        expert: bool,
        pick: &mut Pick<'_, '_>,
    ) -> Choice {
        if d.decider != d.player && !matches!(pick, Pick::Scores(_)) {
            return self.worst(t, obs, d, expert);
        }
        // The shortcut rule plays trial runs on the state the observation shows, which a scoring
        // pick masks, so only a pick that plays answers by it.
        if !self.shortcuts.is_empty()
            && !matches!(pick, Pick::Scores(_))
            && let Some(c) = crate::shortcut::rule(t, obs.shown(), d, self, false)
        {
            return pick.fixed(d, c);
        }
        self.decide_rules(t, obs, d, expert, pick)
    }

    /// [`RolloutPolicy::decide_by`] past its shortcut rule: the answer of the policy's other
    /// rules, for a decision of `d`'s own player.
    pub(super) fn decide_rules<L: Layout>(
        &self,
        t: &GameTable,
        obs: Observation<'_, L>,
        d: &Decision<L>,
        expert: bool,
        pick: &mut Pick<'_, '_>,
    ) -> Choice {
        let p = self.view(t, obs, d.player, expert);
        if t.can_any(
            const {
                vellum_engine::table::Capabilities::any_of([
                    vellum_engine::table::Capability::AlternativeCostRule,
                    vellum_engine::table::Capability::Phyrexian,
                    vellum_engine::table::Capability::AbilityUsedThisTurn,
                    vellum_engine::table::Capability::CommanderTaxInLife,
                ])
            },
        ) && let Some(choice) = policy::special_choice(&p, d, pick)
        {
            return choice;
        }
        match d.kind {
            DecisionKind::Priority => pick.choose(d, |c| c.option().map(|o| p.action(o))),
            // A cast offered during a resolution cannot be held for a later step.
            DecisionKind::CastOffer => pick.choose(d, |c| match c.option() {
                Some(Opt::Cast { slot, how }) => Some(p.cast(slot, how.face(), how.costs())),
                Some(Opt::Pass) => Some(0),
                // "You may play the exiled card" offers a land beside the spells.
                Some(o @ (Opt::PlayLand(_) | Opt::PlayLandFace { .. })) => Some(p.action(o)),
                _ => None,
            }),
            DecisionKind::PlayOrDraw => {
                pick.choose_fixed(d, |c| Some(i32::from(c.option() == Some(Opt::Play))))
            }
            DecisionKind::KeepOrMulligan => {
                let keep = p.keep();
                pick.choose_fixed(d, |c| Some(mulligan_score(keep, c.option())))
            }
            // A "may" is taken; life for an untapped land is paid only from above 10, and a
            // process that may be repeated (Ad Nauseam's, which costs life) goes on only from
            // above 10 as well; life for an "unless" (cumulative upkeep's) is paid only while
            // more than 5 would be left, and a card is revealed for miracle only when its
            // miracle cost could be paid; mana an effect offers (`Purpose::MayPay`) is paid; a
            // commander goes to the command zone (`Purpose::CommandZone`), where it can be cast
            // again; a fight is chosen unless only our creature would die (`Purpose::Fight`);
            // life totals are exchanged only for a higher one (`Purpose::MayExchangeLife`);
            // damage is prevented only to the player themselves (`Purpose::MayPrevent`), and taken
            // for a creature of theirs that it would kill (`Purpose::MayTakeDamage`).
            DecisionKind::YesNo => {
                let yes = match d.prompt.purpose {
                    // What another player chose for our creatures helps that player, so none of
                    // it is paid for, in mana or in life.
                    Purpose::MayPay | Purpose::UnlessPays | Purpose::UnlessPaysLife
                        if matches!(
                            obs.shown().pending(),
                            vellum_engine::state::Pending::AgreeToBlock { .. }
                                | vellum_engine::state::Pending::AgreeToAttack { .. }
                        ) =>
                    {
                        false
                    }
                    // The stakes of a coin flip: go on unless losing it would kill the player
                    // who decides, or that player is dead already. Stop too once an
                    // opponent is at 0 or less, who loses as the spell ends.
                    Purpose::Repeat if d.prompt.count > 0 => {
                        let life = obs.player(p.me).life().quantity_i64();
                        let won = p
                            .enemies()
                            .any(|o| obs.player(o).life().quantity_i64() <= 0);
                        life <= 0 || (!won && life > i64::from(d.prompt.count))
                    }
                    Purpose::PayLife | Purpose::Repeat => {
                        obs.player(p.me).life() > L::Life::from(10u8)
                    }
                    Purpose::UnlessPaysLife => {
                        let life = obs.player(p.me).life().quantity_i64();
                        life - i64::from(d.prompt.count) > 5
                    }
                    Purpose::RevealFirstDraw => {
                        d.about.one_per_stack().sole().is_some_and(|slot| {
                            use vellum_engine::card::Types;
                            obs.shown()
                                .types(t, slot)
                                .intersects(Types::INSTANT.union(Types::SORCERY))
                        })
                    }
                    Purpose::Miracle => miracle_castable(t, obs, d),
                    // "Unless its controller discards their hand": the question is about the
                    // spell on the stack that a no would counter.
                    Purpose::MayPay
                        if let Some(spell) = d.about.one_per_stack().sole().filter(|&slot| {
                            d.prompt.places[0] == vellum_engine::card::Place::Graveyard
                                && d.prompt.cost.is_zero()
                                && obs.object(slot).zone() == vellum_engine::Zone::Stack
                        }) =>
                    {
                        p.discards_hand_for(spell)
                    }
                    // Poison paid for ward is taken only while it leaves the player in the game.
                    Purpose::PayCounters
                        if d.prompt.most == vellum_engine::state::CounterKind::Poison as u16 =>
                    {
                        let poison = obs
                            .shown()
                            .player_counters_of(p.me, vellum_engine::state::CounterKind::Poison)
                            .quantity_i64();
                        let lethal = vellum_engine::Format::CONSTRUCTED.losses().poison;
                        poison + i64::from(d.prompt.count) < i64::from(lethal)
                    }
                    Purpose::Exert => exert_worth(t, obs, d),
                    Purpose::EntryCounter | Purpose::Riot => policy::entry::take_counter(&p, d),
                    Purpose::Graft => policy::entry::graft(obs, d, p.me),
                    Purpose::Tribute => policy::entry::tribute(t, obs, d, p.me),
                    // Fabricate's counters go on a creature with toughness 2 or more, which
                    // they make harder to kill; a smaller one makes Servos.
                    Purpose::Fabricate => d
                        .about
                        .one_per_stack()
                        .sole()
                        .is_some_and(|slot| obs.derived(slot).toughness.quantity_i64() >= 2),
                    // Endure makes the Spirit when it is at least as strong as the permanent.
                    Purpose::Endure => d.about.one_per_stack().sole().is_some_and(|slot| {
                        obs.derived(slot).power.quantity_i64() > i64::from(d.prompt.most)
                    }),
                    // One time counter fewer casts our suspended card a turn sooner. Any other
                    // counter is put.
                    Purpose::PutOrRemoveCounter => {
                        !d.about.one_per_stack().sole().is_some_and(|slot| {
                            let object = obs.object(slot);
                            object.zone() == vellum_engine::Zone::Exile
                                && object.owner() == Some(p.me)
                        })
                    }
                    Purpose::Fight => p.fight_worth(d),
                    // The card of the draw step is worth more than the life for skipping it. Mana
                    // of any type is asked about only for a spell that can be paid for without the
                    // effect, which waits for one that can't.
                    Purpose::SkipStep | Purpose::SpendAnyType => false,
                    Purpose::MayExchangeLife => d.prompt.most > d.prompt.count,
                    // Revealing draws a card only after a wrong guess.
                    Purpose::MayRevealHand => d.prompt.most == 1,
                    // Another flip risks everything, so stop once every reward is earned.
                    Purpose::FlipAgain => d.prompt.most < d.prompt.count,
                    // Heads spares the permanent a coin is flipped for.
                    Purpose::KeepFlip => {
                        (d.about.one_per_stack().sole()).is_none_or(|slot| p.ours(slot))
                    }
                    // Damage is prevented to this player's team, and dealt to an opponent.
                    Purpose::MayPrevent => (d.prompt.prevents_damage_to())
                        .is_some_and(|player| p.friends.contains(player)),
                    Purpose::MayTakeDamage => p.takes_damage(d),
                    Purpose::Discard
                        if d.prompt.part == vellum_engine::card::Part::Whether
                            && t.can(vellum_engine::table::Capability::Dungeons)
                            && t.can(vellum_engine::table::Capability::AlternativeCostRule) =>
                    {
                        !dungeon::keep_venturer(t, obs, d)
                    }
                    _ => true,
                };
                // Life that an effect lets the player pay for mana is never their last.
                let yes = yes
                    && !(matches!(d.prompt.purpose, Purpose::MayPay | Purpose::UnlessPays)
                        && vellum_engine::takes_last_life(obs.shown(), t, p.me, d.prompt.cost));
                pick.choose_fixed(d, |c| {
                    Some(i32::from((c.option() == Some(Opt::Yes)) == yes))
                })
            }
            // A card leaving the player's own hand (a mulligan's, a discard's) is the one least
            // worth holding; anything else is taken by its value, as the legend to keep. Two
            // costs are paid with the least: a crew's creatures, an exile cost's cards.
            DecisionKind::ChooseObject if d.prompt.purpose == Purpose::RingBearer => {
                p.ring_bearer(d, pick)
            }
            DecisionKind::ChooseObject if d.prompt.purpose == Purpose::Enlist => p.enlist(d, pick),
            // Nobody, where the caster can pay for the spell alone, and else the next opponent who
            // could give enough.
            DecisionKind::ChooseObject if d.prompt.purpose == Purpose::AssistHelper => {
                pick.fixed(d, Choice(0))
            }
            // A card to throw at: the opponent's most valuable, and the team's own least
            // valuable. The first aim is a card's center ([`vellum_engine::card::throw::AIMS`]).
            DecisionKind::ChooseObject if d.prompt.purpose == Purpose::Throw => {
                pick.choose_fixed(d, |c| {
                    let slot = c.object()?;
                    let value = p.value(slot);
                    Some(if p.ours(slot) { -value } else { value })
                })
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::Throw => pick.fixed(d, Choice(0)),
            DecisionKind::ChooseObject if let Some(catalog) = Catalog::of(&p, d) => {
                pick.choose_fixed(d, |c| catalog.score(c))
            }
            // A permanent to sacrifice by an effect's count, as annihilator's "defending player
            // sacrifices six permanents": a nonland one, the first offered, and a land only
            // when nothing else is left, so that a pick of six costs six passes and the seat
            // keeps its mana. Its scores are fixed, even in a softmax rollout.
            DecisionKind::ChooseObject if d.prompt.purpose == Purpose::Blight => p.blight(d, pick),
            // Which activation replaces a draw, by its target: an opponent's best permanent, then
            // an opponent, then its team's.
            DecisionKind::ChooseObject
                if d.prompt.purpose == Purpose::Replace && !d.about.is_empty() =>
            {
                pick.choose(d, |c| match c {
                    Candidate::Option(Opt::Player(player)) => Some(if p.friends.contains(player) {
                        -KEEPING
                    } else {
                        0
                    }),
                    _ => c.object().map(|slot| {
                        if p.ours(slot) {
                            -p.value(slot)
                        } else {
                            p.value(slot)
                        }
                    }),
                })
            }
            // Which modifier of damage applies next: the order that deals the least damage.
            DecisionKind::ChooseObject if p.orders_damage(d) => p.damage_order(d, pick),
            DecisionKind::ChooseObject if d.prompt.purpose == Purpose::Sacrifice => pick
                .choose_fixed(d, |c| {
                    let slot = c.object()?;
                    Some(i32::from(
                        !obs.derived(slot)
                            .types
                            .intersects(vellum_engine::card::Types::LAND),
                    ))
                }),
            // A search of more than a library, as Doomsday's of "your library and graveyard":
            // the first library card the decision lists, with nothing scored, so that a pick among sixty
            // or more cards costs one pass over them. With `goals`, the card most relevant to
            // its controller's win goals ([`GameTable::relevance`]), the lowest card index of
            // equals, by fixed scores, which cost one pass too.
            DecisionKind::ChooseObject
                if d.prompt.purpose.is_search()
                    && let Some(first) = beyond_library(obs, d) =>
            {
                if self.rules.goals {
                    pick.choose_fixed(d, |c| Some(goal_pick(t, obs, c.object()?)))
                } else {
                    pick.fixed(d, first)
                }
            }
            DecisionKind::ChooseObject => pick.choose(d, |c| match c {
                Candidate::Option(Opt::Cast { slot, how }) => {
                    let (face, costs) = how.parts();
                    Some(search_cast(&p, slot, face, costs))
                }
                _ => c.object().map(|slot| {
                    let o = obs.object(slot);
                    match d.prompt.purpose {
                        // Counters a cost takes come off the least valuable, as a crew's
                        // creatures and the unblocked attacker a ninjutsu cost returns to its
                        // owner's hand are the least valuable too.
                        Purpose::RemoveCountersAmong => -p.value(slot),
                        purpose @ (Purpose::Crew | Purpose::Saddle) => p.crew_pick(slot, purpose),
                        // "Behold an Elf and exile it" takes the least valuable.
                        Purpose::Behold if vellum_engine::exiles_what_is_beheld(obs.shown(), t) => {
                            p.own_exile(slot)
                        }
                        // Beholding a permanent shows the opponent nothing new.
                        Purpose::Behold => i32::from(o.zone() == Zone::Battlefield),
                        Purpose::Station => p.station_pick(slot),
                        Purpose::OfferToUse => p.offer_pick(slot),
                        // "For each color": one picked for no color yet before any other, as
                        // Call the Spirit Dragons wins with five different Dragons.
                        Purpose::ChooseOfColor if d.about.contains(slot) => {
                            p.value(slot) - 2 * crate::bounded::WORTH
                        }
                        Purpose::ReturnToHandCost => p.return_cost(slot),
                        Purpose::Choose if d.prompt.exiles_one_of_own() => p.own_exile(slot),
                        // Each of several players picks a permanent in secret, and all that were
                        // picked are lost: a seat gives up the least valuable of its own.
                        Purpose::Choose
                            if obs.shown().controller(slot) == p.me
                                && (obs.resolving_ability(t)).is_some_and(
                                    vellum_engine::card::Ability::selects_in_secret,
                                ) =>
                        {
                            p.own_exile(slot)
                        }
                        // A cost that only chooses, or reveals a card in hand, takes nothing, so
                        // it chooses the greatest power, which is what such a spell reads.
                        Purpose::Choose
                            if vellum_engine::objects_being_chosen(obs.shown(), t).is_some() =>
                        {
                            obs.shown().power(t, slot).quantity()
                        }
                        // Craft's materials and forage's Food: a permanent only after every
                        // graveyard card.
                        Purpose::ExileCost | Purpose::ForageCost
                            if o.zone() == Zone::Battlefield =>
                        {
                            p.material_permanent(slot)
                        }
                        // Cards exiled in turns are no cost: the owner's own come back to hand
                        // and the other player's are lost, so each takes the best left.
                        Purpose::ExileCost
                            if (obs.resolving_ability(t))
                                .is_some_and(vellum_engine::card::Ability::exiles_in_turns) =>
                        {
                            p.in_hand(slot)
                        }
                        Purpose::ExileCost | Purpose::ExileOtherCost | Purpose::ForageCost => {
                            -p.in_hand(slot)
                        }
                        // A card put into an opponent's graveyard may help them there, so the
                        // least valuable goes, and one the seat can't see is worth nothing known.
                        Purpose::Process if obs.knows(slot) => -p.in_hand(slot),
                        Purpose::Process => 0,
                        _ if o.zone() == Zone::Hand && o.owner() == Some(p.me) => -p.in_hand(slot),
                        Purpose::KeepByType => p.keep_pick(slot),
                        // The next permanent gains the same ability from the Aura that granted this
                        // one, and is sacrificed in its turn, so the least valuable is chosen.
                        Purpose::AttachTo
                            if obs
                                .resolving_ability(t)
                                .is_some_and(vellum_engine::card::Ability::names_granter) =>
                        {
                            -p.value(slot)
                        }
                        // An opponent's card outside the game, one of which they get: the
                        // least valuable.
                        _ if o.zone() == Zone::Outside && !p.owned_by_us(slot) => -p.value(slot),
                        // An opponent's revealed library cards, those chosen of which go to
                        // their hand: the least valuable.
                        Purpose::Choose
                            if d.prompt.places[0] == vellum_engine::card::Place::Hand
                                && o.zone() == Zone::Library
                                && !p.owned_by_us(slot) =>
                        {
                            -p.value(slot)
                        }
                        // The top of an opponent's library after a fateseal: their worst card
                        // is drawn first.
                        Purpose::Scry if !p.in_our_zone(slot) => -p.in_hand(slot),
                        _ => p.value(slot),
                    }
                }),
            }),
            // Objects given up for a lower cost: none once the cost can be paid, and until
            // then the cheapest, tokens first and then those that make no mana.
            DecisionKind::ChooseUpTo
                if matches!(
                    d.prompt.purpose,
                    Purpose::Sacrifice | Purpose::ExileCost | Purpose::TapCost
                ) && vellum_engine::giving_up_any_number(obs.shown(), t)
                    .is_some_and(|(given, _)| given.less > 0) =>
            {
                p.reducing_sacrifice(d, pick)
            }
            DecisionKind::ChooseUpTo
                if let Some(kinds) = policy::entry::kinds_for_discards(t, obs, d) =>
            {
                policy::entry::discard_for_counters(t, obs, d, p.me, kinds, pick)
            }
            DecisionKind::ChooseUpTo if d.prompt.purpose == Purpose::SacrificeOrDiscard => {
                p.sacrifice_or_discard(d, pick)
            }
            // A sacrifice the seat may end at once, as devour's and exploit's: only the seat's
            // creature tokens with power 1 or less, which are worth least, then the end. Its
            // scores are fixed, so a devour over many creatures is one pass a pick.
            DecisionKind::ChooseUpTo if d.prompt.purpose == Purpose::Sacrifice => pick
                .choose_fixed(d, |c| match c.object() {
                    Some(slot) => small_token(obs, p.me, slot).then_some(1),
                    None => Some(0),
                }),
            // An optional payment of several permanents, all or none, is made only with cheap
            // ones ([`cheap_to_lose`]): declined while there are fewer of them than it takes.
            DecisionKind::ChooseUpTo if d.prompt.purpose == Purpose::MaySacrifice => {
                let mut offers_end = false;
                let mut cheap = 0;
                for option in d.candidates.options() {
                    match option {
                        Opt::Done => offers_end = true,
                        Opt::Object(slot) if cheap_to_lose(obs, slot) => {
                            cheap += obs.shown().multiplicity(slot);
                        }
                        _ => {}
                    }
                }
                let decline = offers_end && cheap < u64::from(d.prompt.count);
                pick.choose_fixed(d, |c| {
                    Some(match c.object() {
                        Some(slot) => i32::from(cheap_to_lose(obs, slot)),
                        None if decline => 2,
                        None => -1,
                    })
                })
            }
            // A payment of creatures with a total power is declined, and one begun ends as soon as it
            // may: creatures of that much power are worth more than what they are given up for.
            DecisionKind::ChooseUpTo if d.prompt.purpose == Purpose::SacrificeByPower => pick
                .choose_fixed(d, |c| {
                    Some(match c.object() {
                        Some(slot) => i32::from(cheap_to_lose(obs, slot)),
                        None => 2,
                    })
                }),
            // Amplify reveals every card it can: revealing costs nothing, and each card adds
            // counters, or mana where a mana ability reveals them. So does attaching each of any number of Equipment to a creature of the
            // seat's, and removing a counter from each of its own permanents, which the card
            // rewards. The scores are fixed, so a choice among many is one pass a pick.
            DecisionKind::ChooseUpTo
                if matches!(
                    d.prompt.purpose,
                    Purpose::Amplify
                        | Purpose::RevealAsEnters
                        | Purpose::RevealForMana
                        | Purpose::AttachEach
                        | Purpose::RemoveCounterEach
                ) && !d.prompt.removes_all_counters() =>
            {
                pick.choose_fixed(d, |c| Some(i32::from(c.object().is_some())))
            }
            DecisionKind::ChooseUpTo if d.prompt.removes_all_counters() => {
                p.remove_all_counters_each(d, pick)
            }
            DecisionKind::ChooseUpTo if d.prompt.purpose == Purpose::AttachTo => {
                p.may_attach_to(d, pick)
            }
            // A proliferate's end comes first, so the default would never proliferate.
            DecisionKind::ChooseUpTo if d.prompt.purpose == Purpose::Proliferate => {
                p.proliferate(d, pick)
            }
            // A cost that taps any number of permanents, for an effect that counts them: every
            // one it can, though its end comes first. The scores are fixed, so a choice among
            // many is one pass a pick.
            DecisionKind::ChooseUpTo
                if d.prompt.purpose == Purpose::TapCost
                    && vellum_engine::chosen_cost_being_paid(obs.shown(), t).is_some_and(
                        |(_, chosen, _)| {
                            use vellum_engine::card::Measure;
                            matches!(chosen.measure, Measure::AtLeast(_) | Measure::ExactlyX)
                        },
                    ) =>
            {
                pick.choose_fixed(d, |c| Some(i32::from(c.object().is_some())))
            }
            // Harmonize's creatures come by greatest power first and "none" last, so the
            // first option taps the creature that reduces the cost most.
            DecisionKind::ChooseUpTo if d.prompt.purpose == Purpose::TapCost => {
                pick.fixed(d, Choice(0))
            }
            // The untap step's end comes first, which would untap every permanent that holds a
            // lock while it stays tapped.
            DecisionKind::ChooseUpTo if d.prompt.purpose == Purpose::KeepTapped => {
                policy::untap::keep_tapped(obs, d, p.me, pick)
            }
            // A splice's end comes first: rollouts splice nothing. Nor do they tap a creature past
            // the power a crew or saddle cost asks, since it could block or attack, unless it
            // triggers on being tapped for a teamwork cost.
            DecisionKind::ChooseUpTo
                if matches!(
                    d.prompt.purpose,
                    Purpose::Splice | Purpose::Crew | Purpose::Saddle
                ) =>
            {
                pick.choose_fixed(d, |c| {
                    Some(match c.option() {
                        Some(Opt::Done) => 1,
                        Some(Opt::Object(slot)) => 2 * i32::from(p.gains_from_teamwork(slot)),
                        _ => 0,
                    })
                })
            }
            DecisionKind::ChooseUpTo => pick.choose(d, |c| match c {
                Candidate::Option(Opt::Cast { slot, how }) => {
                    let (face, costs) = how.parts();
                    Some(search_cast(&p, slot, face, costs))
                }
                _ => match c.object() {
                    Some(slot) => up_to(&p, obs, d, slot),
                    None => Some(0),
                },
            }),
            DecisionKind::Attacker => pick.choose(d, |c| match c.option() {
                Some(Opt::Attack { slot, .. }) => p.attack_score(slot),
                // Its members score alike, so where the policy would attack with one it
                // attacks with all of them in one pick.
                Some(Opt::AttackAll(slot)) => p.attack_score(slot).map(|score| score + 1),
                Some(Opt::Done) => Some(0),
                _ => None,
            }),
            DecisionKind::AttackTarget => pick.choose(d, |c| match c.option() {
                // The one defending player of a game of two.
                Some(Opt::Defender(None)) => {
                    Some(if obs.player(p.leader()).life() <= L::Life::from(6u8) {
                        1000
                    } else {
                        0
                    })
                }
                Some(Opt::AttackPlayer(seat)) => {
                    Some(p.player_target(seat, d.about.one_per_stack().sole()))
                }
                Some(Opt::Defender(Some(walker))) => {
                    Some(p.walker_target(walker, d.about.one_per_stack().sole()))
                }
                _ => None,
            }),
            DecisionKind::Blocker => pick.choose(d, |c| match c.option() {
                Some(Opt::Block(blocker)) => p.best_block(blocker),
                _ => Some(0),
            }),
            DecisionKind::BlockTarget => {
                let blocker = d.about.one_per_stack().sole();
                pick.choose(d, |c| {
                    let attacker = c.object()?;
                    Some(blocker.and_then(|b| p.block(b, attacker)).unwrap_or(0))
                })
            }
            // Either player may divide combat damage: lethal picks name opposing creatures,
            // while exact shares (with banding) assign a number to the creature named in `about`,
            // which may be our own or the opponent's.
            DecisionKind::DamageDivision => pick.choose(d, |c| match c.option() {
                Some(Opt::Lethal(recipient)) => Some(1 + p.value(recipient)),
                Some(Opt::Number(a)) => {
                    Some(p.damage_share(d.about.one_per_stack().sole(), a.to_u8_saturating()))
                }
                _ => Some(0),
            }),
            DecisionKind::Target => {
                let friendly = p.targeting_friendly(d);
                pick.choose(d, |c| Some(p.target(c, friendly)))
            }
            DecisionKind::TargetCount => {
                let sign = p
                    .targeting()
                    .and_then(|(s, f)| p.best_target(s, f))
                    .map_or(-1, |_| 1);
                pick.choose_fixed(d, |c| match c.option() {
                    Some(Opt::Number(n)) => Some(sign * n.quantity()),
                    _ => None,
                })
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::PhyrexianCost => {
                p.phyrexian_mode(d, pick)
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::CostChoice => p.cost_choice(d, pick),
            DecisionKind::Mode if d.prompt.purpose == Purpose::Forage => {
                crate::rollout::costs::forage(d, pick)
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::MayPayEither => {
                p.may_pay_either(d, pick)
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::Replicate => {
                p.replicate_mode(d, pick)
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::RepeatedCost => {
                p.repeated_mode(d, pick)
            }
            // The fewest counters that the spell can be paid for with, where it is worth its mana.
            DecisionKind::Mode if d.prompt.purpose == Purpose::RemoveCountersForReduction => pick
                .choose_fixed(d, |c| match c.option() {
                    Some(Opt::Number(n)) => Some(-n.quantity()),
                    _ => None,
                }),
            DecisionKind::Mode if d.prompt.purpose == Purpose::PayMoreForCounters => {
                let spend = obs
                    .zone(vellum_engine::ZoneKey::Of(p.me, Zone::Hand))
                    .is_empty();
                pick.choose_fixed(d, |c| match c.option() {
                    Some(Opt::Number(n)) if spend => Some(n.quantity()),
                    Some(Opt::Number(n)) if n.quantity() == 0 => Some(1),
                    Some(Opt::Number(_)) => Some(0),
                    _ => None,
                })
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::PayAnyCounters => {
                p.pay_any_counters(d, obs.resolving_ability(t), pick)
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::PayAnyLife => {
                p.pay_any_life(d, pick)
            }
            _ if crate::rollout::dice::asks(d.prompt.purpose) => {
                crate::rollout::dice::decide(obs, d, p.me, pick)
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::DamageShare => {
                p.share_of_limited(d, pick)
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::BidLife => p.bid_life(d, pick),
            // Helping another player to pay for their spell is worth nothing to the one who helps.
            DecisionKind::Mode if d.prompt.purpose == Purpose::AssistPay => {
                pick.fixed(d, Choice::Number(0))
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::PayUpTo => p.replicate_mode(d, pick),
            DecisionKind::Mode if d.prompt.purpose == Purpose::PutCounters => {
                p.put_counters(d, pick)
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::RemoveCounterKind => {
                p.remove_counter_kind(d, pick)
            }
            DecisionKind::Mode
                if matches!(d.prompt.purpose, Purpose::Dungeon | Purpose::Room)
                    && t.can(vellum_engine::table::Capability::Dungeons) =>
            {
                dungeon::choose(t, obs, d, pick)
            }
            // The first option would discard a card whenever no Lesson card is outside the game.
            DecisionKind::Mode if d.prompt.purpose == Purpose::Learn => p.learn(d, pick),
            DecisionKind::Mode if d.prompt.purpose == Purpose::CardToCopy => {
                p.card_to_copy(d, pick)
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::Anchor => {
                anchor::choose(obs, d, pick)
            }
            // The total to distribute "up to": the first option is the fewest.
            DecisionKind::Mode
                if matches!(
                    obs.shown().pending(),
                    vellum_engine::state::Pending::Casting(cast)
                        if matches!(cast.step, vellum_engine::state::CastStep::DivideTotal { .. })
                ) =>
            {
                pick.choose(d, |c| match c.option() {
                    Some(Opt::Number(n)) => i32::try_from(n.quantity_i64()).ok(),
                    _ => None,
                })
            }
            DecisionKind::Mode if d.prompt.purpose == Purpose::ChooseNumber => {
                choose_number_for_damage(t, obs, d, pick)
            }
            DecisionKind::Mode => {
                if t.can(vellum_engine::table::Capability::ModalSpells)
                    && let Some(choice) = p.pawprint_mode(d, pick)
                {
                    return choice;
                }
                pick.choose(d, |_| Some(0))
            }
            // The most X, as many as more colors could count for a spell reading colors spent, or
            // what an ability that takes X life is worth paying. The X of turning a permanent face
            // up is of no spell or ability, so the stack says nothing of it.
            DecisionKind::X => {
                let turning_up = matches!(
                    obs.shown().pending(),
                    vellum_engine::state::Pending::TurningFaceUp { .. }
                );
                let target = (!turning_up)
                    .then(|| {
                        converge_x(t, obs, d)
                            .map(i32::from)
                            .or_else(|| life_for_x(t, obs, d.player))
                    })
                    .flatten();
                pick.choose_fixed(d, |c| match c.option() {
                    Some(Opt::Number(n)) => {
                        let v = n.quantity();
                        // Life that an effect lets the player pay for mana is never their last.
                        let cost = vellum_engine::offers_life_for_mana(obs.shown(), t, p.me)
                            .then(|| vellum_engine::cost_being_cast(obs.shown(), t, n))
                            .flatten();
                        if cost.is_some_and(|cost| {
                            vellum_engine::takes_last_life(obs.shown(), t, p.me, cost)
                        }) {
                            return Some(i32::MIN / 2 - v);
                        }
                        Some(target.map_or(v, |x| -(v - x).abs()))
                    }
                    _ => None,
                })
            }
            // The first: a cost that offers permanents in place of mana lists mana first.
            DecisionKind::TriggerOrder | DecisionKind::PaymentPlan | DecisionKind::ManaPayment => {
                pick.fixed(d, Choice(0))
            }
        }
    }
}

/// The rollout's choice for [`Purpose::ChooseNumber`]: when the resolving ability deals the
/// chosen amount of damage to its controller and a targeted creature (as Volcano Hellion does),
/// picks the least amount that kills the target if the controller survives it, else 0. A number
/// that costs its chooser that much life if it is the highest is one of the small ones
/// ([`secret_number_cap`]). Any other number choice uses the default choice.
fn choose_number_for_damage<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    pick: &mut Pick<'_, '_>,
) -> Choice {
    let Some(desired) = self_and_creature_damage_target(t, obs, d.player) else {
        let most = (t.can(vellum_engine::table::Capability::SecretNumbers))
            .then(|| secret_number_cap(t, obs, d.player))
            .flatten();
        return pick.choose(d, |c| match (most, c.option()) {
            (Some(most), Some(Opt::Number(n))) => {
                let over = (n.quantity_i64() - most).clamp(0, i64::from(i32::MAX));
                Some(-(over as i32))
            }
            _ => Some(0),
        });
    };
    if let vellum_engine::Candidates::NumberRange(max) = d.candidates {
        let clamped = u64::try_from(desired.clamp(0, max.quantity_i64())).unwrap_or(0);
        return pick.fixed(d, Choice::Number(clamped));
    }
    pick.choose_fixed(d, |c| match c.option() {
        Some(Opt::Number(n)) => {
            let diff = (n.quantity_i64() - desired).abs().min(i64::from(i32::MAX));
            Some(-(diff as i32))
        }
        _ => None,
    })
}

/// The most that `player` chooses in secret where the highest number costs that much life
/// ([`vellum_engine::card::ChoiceEffect::asks_secret_numbers`]):
/// a quarter of their life. None when the resolving ability asks no such number.
fn secret_number_cap<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    player: Seat,
) -> Option<i64> {
    use vellum_engine::card::{Behavior, Effect};
    let Behavior::Data(body) = obs.resolving_ability(t)?.body() else {
        return None;
    };
    let secret = |e: &Effect| matches!(e, Effect::Choice(choice) if choice.asks_secret_numbers());
    (body.any(&secret)).then_some(obs.player(player).life().quantity_i64() / 4)
}

/// The least damage that kills the targeted opponent's creature when the resolving ability deals
/// `Amount::ChosenNumber` damage to its controller and that creature, if the controller survives
/// it, else 0. None when the resolving ability is not such a choice.
fn self_and_creature_damage_target<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    player: Seat,
) -> Option<i64> {
    use vellum_engine::card::{Amount, Behavior, Effect, Keywords, Objects, Players, Recipients};
    let entry = obs.resolving_entry()?;
    let Behavior::Data(body) = obs.resolving_ability(t)?.body() else {
        return None;
    };
    let steps: &[Effect] = match body {
        Effect::Sequence(steps) => steps,
        other => std::slice::from_ref(other),
    };
    let spec = steps.iter().find_map(|step| match *step {
        Effect::DealDamage {
            to: Recipients::Both(Players::You, Objects::Target(spec)),
            amount: Amount::ChosenNumber,
        }
        | Effect::Damage(
            DamageInstruction::DealDamageUnpreventable {
                to: Recipients::Both(Players::You, Objects::Target(spec)),
                amount: Amount::ChosenNumber,
            }
            | DamageInstruction::DealDamageUnstoppable {
                to: Recipients::Both(Players::You, Objects::Target(spec)),
                amount: Amount::ChosenNumber,
            },
        ) => Some(spec),
        _ => None,
    })?;
    let obj_ref = entry
        .targets
        .iter()
        .find(|target| target.spec() == spec)
        .and_then(|target| target.as_object())?;
    if !obs.shown().is_current(obj_ref) || !obs.object(obj_ref.slot).on_battlefield() {
        return Some(0);
    }
    if !hostile(obs.shown(), player, obj_ref.slot) {
        return Some(0);
    }
    let derived = obs.derived(obj_ref.slot);
    if derived.keywords.contains(Keywords::INDESTRUCTIBLE) {
        return Some(0);
    }
    let lethal =
        (derived.toughness.quantity_i64() - obs.damage(obj_ref.slot).quantity_i64()).max(0);
    let life = obs.player(player).life().quantity_i64();
    Some(if lethal > 0 && life > lethal {
        lethal
    } else {
        0
    })
}

/// The X a rollout aims for where the spell or ability being announced costs X life
/// ([`vellum_engine::card::CostPart::LifeX`]): at most half of what its player can lose and
/// live, since paying all of it loses the game. None for any other X.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the additional cost of the face being cast"
)]
fn life_for_x<L: Layout>(t: &GameTable, obs: Observation<'_, L>, player: Seat) -> Option<i32> {
    use vellum_engine::card::CostPart;
    let entry = obs.stack().last()?;
    let pays_x_life = if entry.spell().is_some() {
        (t.def(entry.card()).face(entry.face()).additional_cost).contains(&CostPart::LifeX)
    } else {
        entry.ability_in(t)?.cost().pays_x_life()
    };
    pays_x_life.then_some((obs.player(player).life().quantity() - 1).max(0) / 2)
}

/// Whether `slot` is a token that is no creature, or has power 1 or less: what a rollout gives
/// up for an optional payment of permanents.
fn cheap_to_lose<L: Layout>(obs: Observation<'_, L>, slot: L::Slot) -> bool {
    let derived = obs.derived(slot);
    obs.object(slot).is_token()
        && (!derived.types.contains(vellum_engine::card::Types::CREATURE) || { derived.power }
            .quantity_i64()
            <= 1)
}

/// With [`Rules::goals`], the fixed score of picking `slot` in a search beyond the library:
/// its card's relevance to its controller's win goals ([`GameTable::relevance`]) above all,
/// then the lower card index, so that equals keep one order in every rollout. A card the
/// observer does not know scores below every card it does.
fn goal_pick<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> i32 {
    use vellum_engine::CardId as _;
    // Card indices stay below 2^23, so the relevance, a byte, always outweighs them.
    const INDEX: i32 = 1 << 23;
    obs.card(slot).map_or(i32::MIN, |card| {
        let index = i32::try_from(card.index())
            .unwrap_or(INDEX - 1)
            .min(INDEX - 1);
        i32::from(t.relevance(card)) * INDEX - index
    })
}
