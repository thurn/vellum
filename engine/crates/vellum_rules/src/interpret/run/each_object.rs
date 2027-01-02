//! "For each of those cards, [effect]" ([`Effect::ForEachObject`]).
//!
//! Implements: none. The run module owns the order of an effect's instructions.

use vellum_card::{
    Amount, Arrival, CardDef, CostPart, Effect, Filter, Found, ManaCost, Objects, Players, Prompt,
    Purpose, Regeneration, SpecIx, Types,
};

use vellum_kernel::Number as _;
use vellum_kernel::event::Event;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::Run;
use crate::actions::{destroy, sacrifice};
use crate::bitboard::Bitboard;
use crate::card::{Flow, Stop};
use crate::casting::payment;
use crate::decision::{DecisionKind, Opt};
use crate::game::life;
use crate::ids::Seat;
use crate::interpret::{Outcome, choices};
use crate::layout::{Layout, Queue as _, Table};
use crate::state::{Target, TargetPlace, TargetPlaces, placed};
use crate::zones::tokens;

struct EachAcc<'a, L: Layout>(
    &'a mut Outcome<L>,
    &'a mut Outcome<L>,
    &'a mut crate::layout::PerPlayer<L, Bitboard<L::Slot>>,
);

impl<L: Layout> Run<'_, '_, L> {
    /// Carries out `effect` once for each of `objects`, each of them [`Objects::Each`] in it:
    /// "For each of those cards, pay 4 life or put the card on top of your library." The
    /// objects are read once, as the instruction begins, and each turn at the effect begins
    /// from what the instruction before this one did, so [`Objects::Those`] in it is still
    /// that instruction's objects. The outcome is every turn's together. The instructions are
    /// followed in the order written for one object before the next object's turn
    /// (see [CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The
    /// controller of the spell or ability follows its instructions in the order written."
    /// The objects usually take their turns in the order the engine holds them. Where each
    /// player is offered a cost to stop the
    /// effect ([`Effect::UnlessAny`]), the order matters to what they pay, and the controller of
    /// the spell or ability chooses which object is next while someone may still pay
    /// (see CR 608.2d, and [`Run::next_of_yours`]). Where the controller of each carries out the effect
    /// ([`Effect::is_by_each_controller`]), it is done for permanents that have left the
    /// battlefield, once for each however many cards it was ([`Run::one_for_each_permanent`]),
    /// and a player chooses which of theirs is next ([`Run::next_of_a_controller`]). Where the
    /// controller of each faces a villainous choice about it
    /// ([`Effect::is_faced_by_each_controller`]), the first player in turn order faces all of
    /// theirs before the next player does, and the controller of the spell or ability orders each
    /// player's (see [CR 608.2f]): "APNAP order is used to make the primary determination of the
    /// order of those actions. Secondarily, if the action is to be taken on both a player and an
    /// object they control or on multiple objects controlled by the same player, the player who
    /// controls the resolving spell or ability chooses the relative order of those actions." Where the
    /// effect that the controller of each carries out is only to create tokens, every token enters in one event
    /// ([`Run::tokens_for_each`]). Where the effect creates copies or taps permanents one after
    /// another, use game order so slot numbering cannot change the order of those events. Where the effect is only a search that
    /// leaves what it finds in the library ([`Found::KeepWithoutShuffle`]), [`Objects::Those`]
    /// includes what the turns before found, which the search doesn't find again.
    ///
    /// [CR 608.2f]: https://yawgatog.com/resources/magic-rules/#R6082f
    #[inline(never)]
    pub(super) fn for_each_object(&mut self, objects: Objects, effect: &'static Effect) -> Flow {
        let (mut before, outer) = (self.registers.outcome, self.registers.each);
        let by_controllers = effect.is_by_each_controller();
        let by_you = if let Effect::UnlessAny { players, cost, .. } = *effect {
            Some((players, cost))
        } else {
            None
        };
        let scene = self.scene();
        let mut left = match (objects, effect) {
            (
                Objects::Target(spec),
                Effect::CreateTokens {
                    player: Players::ControllerOf(Objects::Each) | Players::OwnerOf(Objects::Each),
                    ..
                },
            ) => scene.targets_with_last_known(spec),
            _ => scene.objects(objects),
        };
        if let Effect::CreateTokens {
            player: player @ Players::ControllerOf(Objects::Each),
            token,
            count: count @ Amount::Fixed(_),
            arrival: Arrival::NONE,
        } = *effect
        {
            if objects == Objects::Those {
                left = self.one_for_each_permanent(left);
            }
            return self.tokens_for_each(left, player, token, count);
        }
        if let Effect::Unless {
            effect: &Effect::Sacrifice(Objects::Each),
            player: Players::ControllerOf(Objects::Each),
            cost,
        } = *effect
            && let [CostPart::LifeFor(amount)] = cost.parts()
        {
            return self.unless_paid_for(left, **amount, None);
        }
        // "For each creature that dealt damage to this creature this turn, destroy that creature
        // unless its controller pays 2 life."
        if let Effect::Unless {
            effect:
                &Effect::Destroy {
                    objects: Objects::Each,
                    regeneration,
                },
            player: Players::ControllerOf(Objects::Each),
            cost,
        } = *effect
            && let [CostPart::Life(life)] = *cost.parts()
        {
            return self.unless_paid_for(left, Amount::Fixed(life), Some(regeneration));
        }
        // "For each creature, its controller sacrifices a permanent of their choice unless they
        // pay {1}."
        if let Effect::Unless {
            effect:
                &Effect::SacrificeChosen {
                    player: Players::ControllerOf(Objects::Each),
                    filter,
                    count: Amount::Fixed(1),
                    distinct_types: Types::NONE,
                    other: false,
                },
            player: Players::ControllerOf(Objects::Each),
            cost,
        } = *effect
            && cost.parts().is_empty()
        {
            return self.sacrifices_unless_paid(left, filter, cost.mana);
        }
        if by_controllers {
            left = self.one_for_each_permanent(left);
        }
        let mut together = Outcome::NOTHING;
        let mut controlled = self.registers.controlled.clone();
        let split = crate::zones::tokens::stack::is_non_uniform_body(effect);
        // A card that one search leaves in the library is not there for the next one to find.
        if chooses_others(effect) {
            before = Outcome::NOTHING;
        }
        let keeps_found = keeps_found(effect);
        // Each target in `Objects::Target` names a single permanent, never a whole token stack.
        let one_per_target = matches!(objects, Objects::Target(_));
        let game_order = self.game_order(left, effect)?;
        let mut ordered = game_order
            .as_ref()
            .map_or(&[][..], |order| order.as_slice());
        while let Some(first) = left.min(|slot| slot) {
            let object = if by_controllers {
                self.next_of_a_controller(left, None)?
            } else if effect.is_faced_by_each_controller() {
                let you = self.you();
                self.next_of_a_controller(left, Some(you))?
            } else if let Some((players, cost)) = by_you
                && payment::any_may_pay(self, players, cost)
            {
                self.next_of_yours(left)?
            } else {
                ordered.first().copied().unwrap_or(first)
            };
            let each = if (split || one_per_target)
                && self.state().has_stacks()
                && self.state().multiplicity(object) > 1
            {
                let one = crate::zones::tokens::stack::split_one(
                    self.game.state,
                    self.game.sink,
                    object,
                )?;
                if one_per_target {
                    left.remove(object);
                }
                // A token taken off a stack that is among "those" is still one of them.
                if before.objects.contains(object) {
                    before.objects.insert(one);
                }
                one
            } else {
                left.remove(object);
                object
            };
            // A split can leave more of this stack to act on.
            if let [slot, rest @ ..] = ordered
                && !left.contains(*slot)
            {
                ordered = rest;
            }
            let acc = EachAcc(&mut before, &mut together, &mut controlled);
            let step = (each, object, effect, one_per_target, keeps_found);
            self.repeat_for_each(step, acc)?;
        }
        self.registers.each = outer;
        self.registers.outcome = together;
        self.registers.controlled = controlled;
        Ok(())
    }

    /// The game order of `objects`, read before any copy enters and changes the battlefield.
    fn game_order(
        &self,
        objects: Bitboard<L::Slot>,
        effect: &Effect,
    ) -> Result<Option<L::Queue<L::Slot, 128>>, crate::fixed::Full> {
        let one_by_one = |effect: &Effect| {
            matches!(
                effect,
                Effect::CreateCopies { .. } | Effect::Tap(Objects::Each)
            )
        };
        let orders = one_by_one(effect)
            || matches!(effect, Effect::Sequence(steps) if steps.iter().any(one_by_one));
        if orders && objects.one_per_stack().several() {
            self.in_game_order(objects).map(Some)
        } else {
            Ok(None)
        }
    }

    /// "For each creature, its controller sacrifices a permanent of their choice unless they pay
    /// {1}" (Fade Away). Each player's creatures are counted as the instruction begins. In turn
    /// order each says for how many of theirs they pay, and pays. Then each with creatures not
    /// paid for chooses that many of their permanents, or all of fewer, and everything chosen is
    /// sacrificed at once
    /// (see [CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)): "the active player
    /// ... makes any choices required, then the next player in turn order ... Then the actions
    /// happen simultaneously." So no permanent sacrificed pays for another creature.
    #[cold]
    #[inline(never)]
    fn sacrifices_unless_paid(
        &mut self,
        objects: Bitboard<L::Slot>,
        filter: Filter,
        cost: ManaCost,
    ) -> Flow {
        let everyone = self.state().players();
        let order: Vec<Seat> = self.state().players_in_turn_order(everyone).collect();
        let counted: Vec<(Seat, Bitboard<L::Slot>, u32)> = order
            .into_iter()
            .map(|player| {
                let theirs = objects.filter(|slot| self.state().controller(slot) == player);
                let count = self.state().each_token(theirs).count();
                (player, theirs, u32::try_from(count).unwrap_or(u32::MAX))
            })
            .filter(|&(_, _, count)| count > 0)
            .collect();
        let mut owed = Vec::new();
        for (player, theirs, count) in counted {
            // One question offers at most 255, so a player who paid that many is asked again.
            let mut paid = 0;
            loop {
                let most = u8::try_from(count - paid).unwrap_or(u8::MAX);
                let (game, resolution) = self.resolving();
                let now = payment::pay_up_to(game, resolution, player, (cost, most), theirs)?;
                let now = u32::try_from(now.number.to_i64()).unwrap_or_default();
                paid += now;
                if now < u32::from(u8::MAX) || paid >= count {
                    break;
                }
            }
            if paid < count {
                owed.push((player, count - paid));
            }
        }
        let mut chosen = Bitboard::EMPTY;
        for (player, count) in owed {
            let candidates = sacrifice::candidates(self, player, filter, false);
            chosen |= sacrifice::pick_to_sacrifice(self, player, candidates, filter, count)?;
        }
        let permanents = self.state().permanents_in(chosen);
        self.registers.outcome = sacrifice::carry_out(self, permanents)?;
        Ok(())
    }

    /// "For each creature, its controller sacrifices it unless they pay X life" (Killing Wave), or
    /// "for each creature ..., destroy that creature unless its controller pays 2 life" where
    /// `destroyed` says whether those can be regenerated (Giant Albatross):
    /// each player, in turn order, chooses for each permanent of `objects` they control whether
    /// to pay `amount` life for it. Then each pays their total and those not paid for are all
    /// sacrificed or destroyed at once
    /// (see [CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)): "the active player
    /// ... makes any choices required, then the next player in turn order ... Then the actions
    /// happen simultaneously." Nobody is offered more than their life covers, counting what
    /// they have already chosen to pay
    /// (see [CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)). The question is about
    /// the permanent the payment keeps.
    #[cold]
    #[inline(never)]
    fn unless_paid_for(
        &mut self,
        objects: Bitboard<L::Slot>,
        amount: Amount,
        destroyed: Option<Regeneration>,
    ) -> Flow {
        let life = self.scene().amount(amount)?.to_i64();
        let count = u16::try_from(life).map_err(|_| crate::fixed::Full::here())?;
        let life = L::Life::try_from_i64(life).ok_or(crate::fixed::Full::here())?;
        let mut unpaid = Bitboard::EMPTY;
        let mut paying = Vec::new();
        let everyone = self.state().players();
        let order: Vec<Seat> = self.state().players_in_turn_order(everyone).collect();
        for player in order {
            let mut owed: Option<L::Life> = None;
            let theirs = objects.filter(|slot| self.state().controller(slot) == player);
            // The player is asked about each token of a stack.
            let theirs = crate::zones::tokens::stack::apart(
                self.game.state,
                self.game.sink,
                theirs,
                u64::MAX,
            )?;
            for one in theirs.one_per_stack().sorted(|slot| slot) {
                let (game, resolution) = self.resolving();
                let total = owed.map_or(life, |owed| owed + life);
                let prompt = payment::UNLESS_LIFE.count(count);
                let about = Bitboard::single(one);
                if life::can_pay_total(game.state, game.table, player, total)
                    && choices::yes_no(game, resolution, player, prompt, about)?
                {
                    owed = Some(total);
                } else {
                    unpaid.insert(one);
                }
            }
            paying.extend(owed.map(|owed| (player, owed)));
        }
        for (player, owed) in paying {
            let (game, resolution) = self.resolving();
            life::pay(game, player, owed)?;
            game.sink.note(Event::ResolutionPayment {
                player,
                item: resolution.entry.clone(),
            });
        }
        let permanents = self.state().permanents_in(unpaid);
        self.registers.outcome = match destroyed {
            Some(regeneration) => destroy::destroy_these(self, permanents, regeneration)?,
            None => sacrifice::carry_out(self, permanents)?,
        };
        Ok(())
    }

    /// "For each creature exiled this way, its controller creates [count] [token] tokens": one
    /// instruction to several players, whose tokens all enter in one event (see [CR 608.2f]):
    /// "Some spells and abilities include actions taken on multiple players and/or objects. In
    /// most cases, each such action is processed simultaneously." So "whenever one or more
    /// creatures enter" triggers once for a player who lost several. A melded or merged permanent
    /// that left as several cards is one of `objects` ([`Run::one_for_each_permanent`]).
    ///
    /// [CR 608.2f]: https://yawgatog.com/resources/magic-rules/#R6082f
    #[cold]
    #[inline(never)]
    fn tokens_for_each(
        &mut self,
        objects: Bitboard<L::Slot>,
        player: Players,
        token: &'static CardDef,
        count: Amount,
    ) -> Flow {
        let outer = self.registers.each;
        let mut creators = Vec::new();
        // Each token of a stack is one of the objects, so its player creates once for each.
        let each = (self.state().each_token(objects)).sorted(|slot, tokens| (slot, tokens));
        for (object, tokens) in each {
            self.registers.each = Some(object);
            creators.push((self.scene().players(player), tokens));
        }
        self.registers.each = outer;
        self.registers.outcome = tokens::create_by_each(self, &creators, token, count)?;
        Ok(())
    }

    /// Makes `player` "that player" and returns who was, for the caller to put back.
    pub(crate) fn as_that_player(&mut self, player: Option<Seat>) -> Option<Seat> {
        std::mem::replace(&mut self.registers.that_player, player)
    }

    /// Carries out `effect` for `each` once per departed stack token, folding outcomes and
    /// controlled objects.
    fn repeat_for_each(
        &mut self,
        (each, object, effect, one_per_target, keeps_found): (
            L::Slot,
            L::Slot,
            &'static Effect,
            bool,
            bool,
        ),
        EachAcc(before, together, controlled): EachAcc<'_, L>,
    ) -> Flow {
        let repeats = self.departed_repeats(each, object, one_per_target);
        for _ in 0..repeats {
            self.registers.each = Some(each);
            self.registers.outcome = *before;
            self.carry_out(effect)?;
            *together = together.with(self.registers.outcome)?;
            if keeps_found {
                *before = before.with(self.registers.outcome)?;
            }
            let its = &self.registers.controlled;
            *controlled = Table::from_fn(|player| controlled[player] | its[player]);
        }
        Ok(())
    }

    /// How many times `for_each_object` must run for `each`: once, or once for each token of a
    /// stack that already left the battlefield and now has multiplicity 1 in its new zone.
    #[inline]
    fn departed_repeats(&self, each: L::Slot, object: L::Slot, one_per_target: bool) -> u64 {
        if each == object
            && !one_per_target
            && L::Multiplicity::SUPPORTED
            && !self.registers.stacks_left.is_empty()
        {
            1u64.saturating_add(self.scene().departed_stack_tokens(Bitboard::single(each)))
        } else {
            1
        }
    }

    /// `objects`, with one card for each permanent the effect moved. A melded or merged permanent
    /// left as several cards ([`Run::with_piles`]), and only the one that was the target has what
    /// is known of the permanent. Where no target was moved, `objects` as they are.
    #[cold]
    #[inline(never)]
    fn one_for_each_permanent(&self, objects: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        let scene = self.scene();
        let targets = objects.filter(|slot| scene.target_moved(slot).is_some());
        if targets.is_empty() { objects } else { targets }
    }

    /// Which of `left`, which is not empty, the effect is done for next, as the controller of
    /// the spell or ability chooses where there are several
    /// (see [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an effect of
    /// a spell or ability offers any choices other than choices already made as part of
    /// casting the spell, activating the ability, or otherwise putting the spell or ability on
    /// the stack, the player announces these while applying the effect."
    #[cold]
    #[inline(never)]
    fn next_of_yours(&mut self, left: Bitboard<L::Slot>) -> Result<L::Slot, Stop> {
        let first = left.min(|slot| slot).expect("an object left");
        if !left.one_per_stack().several() {
            return Ok(first);
        }
        let you = self.you();
        let (game, resolution) = self.resolving();
        choices::pick(game, resolution, you, left, Prompt::new(Purpose::Choose))
    }

    /// Which of `left`, which is not empty, the effect is done for next: one of those that the
    /// first player in turn order to have controlled any controlled. Where there are several,
    /// `orders` chooses, or that player if it is `None` (see CR 608.2d).
    #[cold]
    #[inline(never)]
    fn next_of_a_controller(
        &mut self,
        left: Bitboard<L::Slot>,
        orders: Option<Seat>,
    ) -> Result<L::Slot, Stop> {
        let scene = self.scene();
        let theirs = |player: Seat| left.filter(|slot| scene.last_controller(slot) == player);
        let everyone = self.state().players();
        let found = (self.state().players_in_turn_order(everyone))
            .map(|player| (player, theirs(player)))
            .find(|(_, theirs)| !theirs.is_empty());
        let first = left.min(|slot| slot).expect("an object left");
        match found {
            Some((player, theirs)) if theirs.one_per_stack().several() => {
                let (game, resolution) = self.resolving();
                let prompt = Prompt::new(Purpose::Choose);
                choices::pick(game, resolution, orders.unwrap_or(player), theirs, prompt)
            }
            Some((_, theirs)) => Ok(theirs.min(|slot| slot).unwrap_or(first)),
            // Its controller has left the game.
            None => Ok(first),
        }
    }
}

/// Whether `effect` is only a search that leaves what it finds in the library, or an offer of one, or
/// a choice among what was not chosen before ([`chooses_others`]).
#[inline]
fn keeps_found(effect: &Effect) -> bool {
    let effect = if let Effect::May { effect, .. } = effect {
        effect
    } else {
        effect
    };
    matches!(
        effect,
        Effect::Search {
            found: Found::KeepWithoutShuffle,
            ..
        } | Effect::SearchZones {
            found: Found::KeepWithoutShuffle,
            ..
        }
    ) || chooses_others(effect)
}

/// Whether `effect` is only a choice among objects not chosen before it: "for each creature that died
/// this way, put a creature card ... onto the battlefield" takes as many different cards, and an
/// instruction after them puts all of them there at once.
#[inline]
fn chooses_others(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::Choose {
            among: Objects::ExceptThose(_),
            ..
        }
    )
}

impl<L: Layout> Run<'_, '_, L> {
    /// Carries out `effect` once for each target of `spec` that was legal as the resolution
    /// began, those of each player in turn order from the active player, a permanent with its
    /// controller (see [CR 608.2f]): "APNAP order is used to make the primary determination of
    /// the order of those actions. Secondarily, if the action is to be taken on both a player
    /// and an object they control or on multiple objects controlled by the same player, the
    /// player who controls the resolving spell or ability chooses the relative order of those
    /// actions." Each of those choices is made as its turn comes, after what was done for the
    /// targets before it. While the effect is carried out for one target, no other target of
    /// `spec` counts, so the effect's "that player or planeswalker" names it.
    ///
    /// [CR 608.2f]: https://yawgatog.com/resources/magic-rules/#R6082f
    #[cold]
    #[inline(never)]
    pub(super) fn for_each_target(&mut self, spec: SpecIx, effect: &'static Effect) -> Flow {
        let legal = self.registers.legal.clone();
        let mine: Vec<(TargetPlace, Target<L>)> = placed(self.resolving.entry.targets.as_slice())
            .filter(|&(place, target)| target.spec() == spec && legal.contains(place))
            .collect();
        let others: Vec<TargetPlace> = placed(self.resolving.entry.targets.as_slice())
            .filter(|&(place, target)| target.spec() != spec && legal.contains(place))
            .map(|(place, _)| place)
            .collect();
        let active = self.state().turn().active();
        let everyone = self.scene().players(Players::EachPlayer);
        let ordered = !effect.is_alike_in_any_order();
        let players: Vec<Seat> = (self.state())
            .players_in_turn_order_from(active, everyone)
            .collect();
        for player in players {
            let mut theirs: Vec<(TargetPlace, Target<L>)> = (mine.iter().copied())
                .filter(|(_, target)| {
                    let of = target.as_player().or_else(|| {
                        let object = target.as_object()?;
                        Some(self.state().controller(object.slot))
                    });
                    of == Some(player)
                })
                .collect();
            while !theirs.is_empty() {
                let next = if ordered && theirs.len() > 1 {
                    self.next_target(&theirs)?
                } else {
                    0
                };
                let (place, _) = theirs.remove(next);
                let mut only = TargetPlaces::default();
                for &other in others.iter().chain([&place]) {
                    only.insert(other);
                }
                self.registers.legal = only;
                self.instruction(effect)?;
            }
        }
        self.registers.legal = legal;
        Ok(())
    }

    /// Which of `targets`, players and permanents of one player, the effect is done for next, as
    /// the controller of the spell or ability chooses (see CR 608.2f).
    #[cold]
    #[inline(never)]
    fn next_target(&mut self, targets: &[(TargetPlace, Target<L>)]) -> Result<usize, Stop> {
        let offered: Vec<Opt<L>> = (targets.iter())
            .filter_map(|(_, target)| match target.as_player() {
                Some(player) => Some(Opt::Player(player)),
                None => target.as_object().map(|object| Opt::Object(object.slot)),
            })
            .collect();
        let you = self.you();
        let (game, resolution) = self.resolving();
        let chosen = choices::option(
            game,
            resolution,
            you,
            DecisionKind::ChooseObject,
            offered.iter().copied(),
            Prompt::new(Purpose::Choose).most(1),
            Bitboard::EMPTY,
        )?;
        Ok((offered.iter())
            .position(|&option| option == chosen)
            .expect("an offered target"))
    }
}
