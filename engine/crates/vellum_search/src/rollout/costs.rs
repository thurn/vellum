//! The rollout policy's answers to a choice of costs ([`Purpose::CostChoice`]), to whether
//! and how to forage ([`Purpose::Forage`]) and to blight ([`Purpose::Blight`]).
//!
//! The default answers would blight before paying mana it has spare, and put the counters on
//! the first creature offered, which may be its best. Each answer reads only what the deciding
//! seat can see: the costs of the spell or ability it is casting, and its own creatures.
//!
//! [`Purpose::CostChoice`]: vellum_engine::card::Purpose::CostChoice
//! [`Purpose::Blight`]: vellum_engine::card::Purpose::Blight
//! [`Purpose::Forage`]: vellum_engine::card::Purpose::Forage

use crate::bounded::Quantity as _;
use vellum_engine::card::{
    Ability, Behavior, Condition, CostAction, CostPart, Effect, Objects, Players, Words,
};
use vellum_engine::filter::Filter;
use vellum_engine::{Choice, Decision, Layout, Opt, UnsignedNumber as _, Zone, ZoneKey};

use super::Pick;
use super::policy::Policy;
use super::sacrifices::{CHEAP, FIRST};

impl<L: Layout> Policy<'_, L> {
    /// The answer to a choice of costs: the first alternative of mana alone that is offered,
    /// which the engine offers only where the seat can pay it with the rest of the cost; else
    /// the first offered.
    pub(super) fn cost_choice(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        pick.choose_fixed(d, |c| match c.option() {
            Some(Opt::Number(n)) => {
                let index = n.to_u8_saturating();
                let only_mana = vellum_engine::cost_alternative(self.obs.shown(), self.t, index)
                    .is_some_and(|cost| cost.parts().is_empty());
                Some(i32::from(only_mana))
            }
            _ => None,
        })
    }

    /// Whether and how to pay "you may discard a card or pay {2}": the mana where it is offered,
    /// which keeps the card, else the way that costs the least of what the seat can spare
    /// ([`Self::spared`]), else life while more than 5 would be left, as for any other "unless",
    /// else neither.
    pub(super) fn may_pay_either(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let costs = self
            .obs
            .resolving_ability(self.t)
            .map_or(&[][..], vellum_engine::offered_costs);
        pick.choose_fixed(d, |c| match c.option() {
            Some(Opt::Number(way)) => {
                match costs.get(usize::from(way.to_u8_saturating()))?.parts() {
                    [] => Some(i32::MAX),
                    [CostPart::Chosen(action, chosen)] => self.spared(*action, &chosen.filter),
                    [CostPart::Life(n)] => {
                        let life = self.obs.player(self.me).life().quantity_i64();
                        (life - i64::from(*n) > 5).then_some(1)
                    }
                    _ => None,
                }
            }
            _ => Some(0),
        })
    }

    /// Whether paying the resolving ability's optional cost would counter or remove a spell or
    /// permanent the seat's team controls: an "any player may [pay]. If a player does, [counter
    /// this / move this off the battlefield]" composition.
    pub(super) fn pays_against_own(&self) -> bool {
        let Some(entry) = self
            .obs
            .resolving_entry()
            .or_else(|| self.obs.shown().stack().last())
        else {
            return false;
        };
        if !self.friends.contains(entry.controller()) {
            return false;
        }
        let Some(Behavior::Data(body)) = entry.ability_in(self.t).map(Ability::body) else {
            return false;
        };
        any_player_removes_this(body)
    }

    /// An optional payment of several permanents, all or none, is declined when it would act
    /// against the seat's own spell or permanent ([`Self::pays_against_own`]), or while fewer
    /// cheap permanents ([`super::decide::cheap_to_lose`]) than it takes are offered.
    pub(super) fn may_sacrifice(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let mut offers_end = false;
        let mut cheap = 0;
        for option in d.candidates.options() {
            match option {
                Opt::Done => offers_end = true,
                Opt::Object(slot) if super::decide::cheap_to_lose(self.obs, slot) => {
                    cheap += self.obs.shown().multiplicity(slot);
                }
                _ => {}
            }
        }
        let decline = offers_end && (self.pays_against_own() || cheap < u64::from(d.prompt.count));
        pick.choose_fixed(d, |c| {
            Some(match c.object() {
                Some(slot) => i32::from(super::decide::cheap_to_lose(self.obs, slot)),
                None if decline => 2,
                None => -1,
            })
        })
    }

    /// Whether to discard the hand so that `spell` is not countered: with no card to lose, or
    /// where the spell is worth more than every card in the hand together.
    pub(super) fn discards_hand_for(&self, spell: L::Slot) -> bool {
        let hand = self.obs.zone(ZoneKey::Of(self.me, Zone::Hand));
        hand.is_empty()
            || self.value(spell)
                > self
                    .obs
                    .shown()
                    .unstacked(hand)
                    .fold(0i32, |lost, card| lost.saturating_add(self.in_hand(card)))
    }

    /// How gladly the seat gives the object it values least among those that pay `action`: the
    /// cards of its hand that `filter` accepts, or its permanents. None where that object is worth
    /// more than the card or two the payment brings, or is a land it still needs in play.
    fn spared(&self, action: CostAction, filter: &Filter) -> Option<i32> {
        let zone = if action == CostAction::Discard {
            Zone::Hand
        } else {
            Zone::Battlefield
        };
        let owned = self.obs.zone(ZoneKey::Of(self.me, zone));
        let given = owned.filter(|slot| self.obs.matches(self.t, filter, slot, &Words::NONE));
        let (worth, _) = given.min(|slot| (self.kept_worth(slot), slot))?;
        (worth < CHEAP).then(|| FIRST - worth)
    }

    /// What keeping an object is worth against a payment: nothing for a token or a land in hand,
    /// as much as a land in hand for one in play, which counts the lands the seat has, and
    /// otherwise its value.
    fn kept_worth(&self, slot: L::Slot) -> i32 {
        let object = self.obs.object(slot);
        let in_hand = object.zone() == Zone::Hand;
        if object.is_token() || (in_hand && self.is_land(slot)) {
            0
        } else {
            self.in_hand(slot).clamp(0, FIRST - 1)
        }
    }

    /// The creature to blight: the one that survives the counters with the least power, then
    /// a token, then the one with the least power.
    pub(super) fn blight(&self, d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
        let counters = i64::from(d.prompt.count.max(1));
        pick.choose_fixed(d, |c| {
            let slot = c.object()?;
            let derived = self.obs.derived(slot);
            let power = derived.power.quantity_i64().clamp(-100, 100);
            let survives = derived.toughness.quantity_i64() > counters;
            let token = self.obs.object(slot).is_token();
            let rank = if survives { 2 } else { i64::from(token) };
            Some(i32::try_from(rank * 1000 - power).unwrap_or(0))
        })
    }
}

/// Whether and how to forage: by exiling cards of the graveyard where that is offered, which
/// keeps the Food, else by sacrificing a Food, and declining only when neither is offered.
pub(super) fn forage<L: Layout>(d: &Decision<L>, pick: &mut Pick<'_, '_>) -> Choice {
    pick.choose_fixed(d, |c| match c.option() {
        Some(Opt::Number(n)) => Some(if n.to_u8_saturating() == 0 { 2 } else { 1 }),
        Some(Opt::Done) => Some(0),
        _ => None,
    })
}

/// Whether `body` is "any player may [pay]. If a player does, [counter this / move this off the
/// battlefield]", matching `vellum_card_text`'s `any_player_may` composition.
fn any_player_removes_this(body: &Effect) -> bool {
    let Effect::ForEachPlayer {
        players: Players::EachPlayer,
        starting_with_you: false,
        effect:
            &Effect::Sequence(
                &[
                    Effect::MayPay {
                        player: Players::ThatPlayer,
                        ..
                    },
                    Effect::If {
                        condition: Condition::Did,
                        then,
                        otherwise: None,
                    },
                ],
            ),
    } = *body
    else {
        return false;
    };
    matches!(
        *then,
        Effect::Counter(Objects::This)
            | Effect::CounterInto {
                spells: Objects::This,
                ..
            }
            | Effect::Destroy {
                objects: Objects::This,
                ..
            }
            | Effect::Exile(Objects::This)
            | Effect::Sacrifice(Objects::This)
            | Effect::ReturnToHand(Objects::This)
            | Effect::PutIntoGraveyard(Objects::This)
            | Effect::PutIntoLibrary {
                objects: Objects::This,
                ..
            }
    )
}
