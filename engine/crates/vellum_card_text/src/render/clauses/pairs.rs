//! Which two adjacent instructions are written together.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::number;
use crate::effect::{Amount, Effect, Objects, PickLimit, Players};
use crate::ids::Zone;

impl Ctx {
    /// Renders two adjacent instructions when their combined wording depends on both.
    pub(super) fn join_pair(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        self.hidden_put(effect, next)
            .or_else(|| self.put_up_to_from_hand_or_graveyard(effect, next))
            .or_else(|| self.explored_twice(previous, effect, next))
            .or_else(|| self.chosen_cards_returned(previous, effect, next))
            .or_else(|| self.chosen_attach(effect, next))
            .or_else(|| self.chapter_self_return(effect, next))
            .or_else(|| self.any_number_and(effect, next))
            .or_else(|| self.up_to_total_returned(effect, next))
            .or_else(|| self.one_sacrificed(effect, next))
            .or_else(|| self.chosen_put(previous, effect, next))
            .or_else(|| self.chosen_hand_from_among(previous, effect, next))
            .or_else(|| self.chosen_exile(effect, next))
            .or_else(|| self.up_to_one_exiled(effect, next))
            .or_else(|| self.exiled_card_put_into_graveyard(effect, next))
            .or_else(|| self.exile_two_targets(effect, next))
            .or_else(|| self.chosen_return_to_hand(effect, next))
            .or_else(|| self.chosen_at_random(effect, next))
            .or_else(|| self.chosen_put_on_top(effect, next))
            .or_else(|| self.chosen_and_graveyard_exiled(effect, next))
            .or_else(|| self.discard_up_to_then_draw(effect, next))
            .or_else(|| self.revealed_hand_discard_all(effect, next))
            .or_else(|| self.grant_hexproof_together(effect, next))
            .or_else(|| self.shuffle_then_mill(effect, next))
            .or_else(|| self.counter_on_one_of_targets(effect, next))
            .or_else(|| self.chosen_then_countered(effect, next))
            .or_else(|| super::chosen::exiled_from_graveyard_with_counter(effect, next))
            .or_else(|| self.this_way_pair(effect, next))
            .or_else(|| for_each_kept_on_top(previous, effect, next))
    }
}

impl Ctx {
    /// "Target creature you control explores, then it explores again": the same object
    /// exploring twice in a row. One that the instruction before returned to the battlefield
    /// is "that creature".
    fn explored_twice(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (&Effect::Explore(first), &Effect::Explore(second)) = (effect, next) else {
            return None;
        };
        if first != second || self.is_plural(first) {
            return None;
        }
        let returned = matches!(
            previous,
            Some(Effect::ReturnToBattlefield(Objects::Target(_)))
        );
        let who = if returned && first == Objects::Those {
            "that creature".to_owned()
        } else {
            self.objects(first)
        };
        Some(format!("{who} explores, then it explores again"))
    }

    /// "Then return up to two creature cards from your graveyard to your hand": a choice whose
    /// cards are only returned is said with the verb of the move.
    fn chosen_cards_returned(
        &mut self,
        previous: Option<&Effect>,
        choose: &Effect,
        bounce: &Effect,
    ) -> Option<String> {
        let &Effect::ChooseCards {
            player: Players::You,
            among:
                Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: &Players::You,
                    filter,
                },
            count: Amount::Fixed(count),
            limit: PickLimit::UpTo,
            ..
        } = choose
        else {
            return None;
        };
        if count == u8::MAX || !matches!(bounce, Effect::ReturnToHand(Objects::Those)) {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = count != 1;
        let clause = self.clause(Players::You, ("return", "returns"), |ctx| {
            let kind = Kind::Card(None);
            let noun = ctx.noun(filter, kind);
            let cards = if count == 1 {
                noun.singular(kind)
            } else {
                noun.plural(kind)
            };
            format!(
                "up to {} {cards} from your graveyard to your hand",
                number(count)
            )
        });
        Some(if previous.is_some() {
            format!("then {clause}")
        } else {
            clause
        })
    }
}

/// "Then for each card you put on top of your library, you draw a card and you lose 3 life": a
/// draw and a loss of life counted by what a surveil left on top ([`Amount::KeptOnTop`]).
fn for_each_kept_on_top(previous: Option<&Effect>, draw: &Effect, lose: &Effect) -> Option<String> {
    if let (
        Some(Effect::Surveil { .. }),
        &Effect::Draw {
            player: Players::You,
            count: Amount::KeptOnTop,
        },
        &Effect::LoseLife {
            player: Players::You,
            amount: Amount::Times(life, &Amount::KeptOnTop),
        },
    ) = (previous, draw, lose)
    {
        Some(format!(
            "then for each card you put on top of your library, you draw a card and you lose \
             {life} life"
        ))
    } else {
        None
    }
}

/// Whether `effects` begins with a draw counted by what a surveil left on top, which is written
/// with the loss of life after it ([`for_each_kept_on_top`]).
pub(in crate::render) fn draws_kept_on_top(effects: &[Effect]) -> bool {
    matches!(
        effects,
        [
            Effect::Draw {
                count: Amount::KeptOnTop,
                ..
            },
            ..
        ]
    )
}
