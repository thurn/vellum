//! What players are offered in turn or as they choose: a card exiled to copy, the first player to
//! pay or be willing, and a choice paid for.

use super::super::Ctx;
use super::super::filters::Kind;
use super::choose::{own_cards, typed};
use crate::effect::{Amount, Effect, Objects, Players, Recipients};
use crate::{ChosenKind, Cost, Duration, Filter, Modification, Zone};

impl Ctx {
    /// "Exile a creature card from your graveyard. Create a token that's a copy of it": the
    /// mandatory pick of a card of your graveyard and the exile of it are one instruction.
    pub(in crate::render) fn exile_a_card_to_copy(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Choose {
                player: Players::You,
                among,
                optional: false,
                hidden: false,
                ..
            },
            Effect::Exile(Objects::Those),
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        if !matches!(rest.first(), Some(Effect::CreateCopies { .. })) || !own_cards(*among) {
            return None;
        }
        let chosen = self.choose(Players::You, *among, false);
        let card = chosen.first()?.strip_prefix("choose ")?;
        let mut text = vec![format!(
            "exile {}",
            card.replace(" in your graveyard", " from your graveyard")
        )];
        text.extend(self.sequence(rest));
        Some(text)
    }

    /// Each player chooses before the single exile instruction moves all chosen objects.
    pub(in crate::render) fn exile_from_hand_or_battlefield(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            first @ ..,
            Effect::ForEachPlayer {
                players: Players::EachOpponent,
                starting_with_you: false,
                effect:
                    Effect::Choose {
                        player: Players::ThatPlayer,
                        among: Objects::And(hand, permanents),
                        optional: false,
                        hidden: false,
                        ..
                    },
            },
            Effect::Exile(Objects::Those),
        ] = effects
        else {
            return None;
        };
        if **hand != crate::effect::build::hand_of(&Players::ThatPlayer)
            || **permanents
                != crate::effect::build::permanents_controlled_by(
                    &Players::ThatPlayer,
                    crate::Filter::Any,
                )
        {
            return None;
        }
        let mut text = self.sequence(first);
        if let [draw] = text.as_mut_slice()
            && draw.starts_with("draw ")
        {
            draw.insert_str(0, "you ");
        }
        text.push(
            "each opponent exiles a card from their hand or a permanent they control".to_owned(),
        );
        Some(text)
    }

    /// An [`Effect::FirstToPay`]: "any other player may pay 2 life. If a player does, [paid].
    /// Otherwise, [unpaid]".
    pub(super) fn first_to_pay(
        &mut self,
        players: Players,
        cost: Cost,
        paid: &'static Effect,
        unpaid: &'static Effect,
    ) -> Vec<String> {
        let who = match players {
            Players::EachOther(&Players::ThatPlayer) => "any other player".to_owned(),
            Players::EachOpponent => "any opponent".to_owned(),
            Players::EachPlayer => "any player".to_owned(),
            other => self.player(other),
        };
        let cost = if matches!(cost.parts(), [crate::CostPart::ItsManaCost]) {
            "pay that spell's mana cost".to_owned()
        } else {
            self.cost_text(&cost).to_lowercase()
        };
        let paid = self.effect(paid).join(", and ");
        let unpaid = self.effect(unpaid).join(", and ");
        let mut clauses = vec![
            format!("{who} may {cost}"),
            format!("if a player does, {paid}"),
        ];
        if !unpaid.is_empty() {
            clauses.push(format!("otherwise, {unpaid}"));
        }
        clauses
    }

    /// "An opponent may gain control of a creature you control of their choice for as long as
    /// this creature remains on the battlefield": you choose the opponent, and that player may
    /// choose the creature.
    pub(super) fn opponent_takes_one(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Player,
                among: Some(&Filter::Whose(&Players::EachOpponent)),
            },
            Effect::Choose {
                player: Players::Chosen,
                among:
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter,
                    },
                optional: true,
                ..
            },
            Effect::Modify {
                objects: Objects::Those,
                modifications: &[Modification::ControlBy(&Players::Chosen)],
                duration: Duration::WhileSource(bound),
            },
        ] = effects
        else {
            return None;
        };
        let one = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let lasting = super::super::words::source_bound(bound, &self.this);
        Some(vec![format!(
            "an opponent may gain control of {one} of their choice {lasting}"
        )])
    }

    /// An [`Effect::FirstWilling`]: "any opponent may [accept]. If a player does, [rest]. Otherwise, [decline]".
    pub(super) fn first_willing(
        &mut self,
        players: Players,
        accept: &'static Effect,
        decline: &'static Effect,
    ) -> Vec<String> {
        // "... unless that creature's controller has ~ deal that much damage to them."
        if let (
            Players::ControllerOf(_),
            &Effect::DealDamage {
                to: Recipients::Players(Players::ThatPlayer),
                amount,
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(_),
                amount: declined,
            },
        ) = (players, accept, decline)
            && amount == declined
            && !matches!(amount, Amount::Fixed(_))
        {
            let mut clauses = self.effect(decline);
            if let Some(last) = clauses.last_mut() {
                last.push_str(
                    " unless that creature's controller has ~ deal that much damage to them",
                );
            }
            return clauses;
        }
        let who = match players {
            Players::EachOpponent => "any opponent".to_owned(),
            Players::EachPlayer => "any player".to_owned(),
            other => self.player(other),
        };
        let (first, rest) = match *accept {
            Effect::Sequence([first, rest @ ..]) => (first, rest),
            _ => (accept, &[][..]),
        };
        let mut out = Vec::new();
        let either = self.offered_either(first);
        let does = if either.is_some() {
            "does either"
        } else {
            "does"
        };
        if let Some(either) = either {
            out.push(format!("{who} may {either}"));
        } else if let Effect::PutIntoGraveyard(objects) = *first {
            let whose = if self.those_yours || self.revealed_yours {
                "your graveyard"
            } else {
                "its owner's graveyard"
            };
            let cards = self.objects(objects);
            out.push(format!("{who} may have you put {cards} into {whose}"));
        } else {
            let first_text = self.effect(first).join(" ");
            out.push(format!("{who} may {first_text}"));
        }
        if !rest.is_empty() {
            let saved = self.plural;
            self.plural = false;
            let rest_text = self.sequence(rest).join(", and ");
            self.plural = saved;
            out.push(format!("if a player {does}, {rest_text}"));
        }
        if !matches!(decline, Effect::Sequence([])) {
            let decline_text = self.effect(decline).join(", and ");
            out.push(format!("otherwise, {decline_text}"));
        }
        out
    }
    /// "Sacrifice two lands of their choice or have this enchantment deal 5 damage to that player":
    /// a choice between instructions, each to the player it is offered to. `None` for anything else.
    fn offered_either(&mut self, first: &Effect) -> Option<String> {
        let Effect::Choice(crate::ChoiceEffect::OneOfBy {
            player: Players::ThatPlayer,
            effects,
            villainous: false,
        }) = *first
        else {
            return None;
        };
        let options: Vec<String> = effects
            .iter()
            .map(|option| {
                let said = self.effect(option).join(" and ");
                if let Some(act) = said.strip_prefix("that player sacrifices ") {
                    format!("sacrifice {act}")
                } else if let Some((source, dealt)) = said.split_once(" deals ") {
                    format!("have {source} deal {dealt}")
                } else {
                    said
                }
            })
            .collect();
        Some(super::super::words::list(&options, "or"))
    }

    /// "[Player] may choose any number of tapped creatures they control and pay {2} for each
    /// creature chosen this way", a choice the next instruction asks to be paid for.
    pub(super) fn choose_and_pay(
        &mut self,
        player: Players,
        among: Objects,
        each: crate::ManaCost,
    ) -> Vec<String> {
        self.may = true;
        self.plural = true;
        self.chosen_among = Some(among);
        vec![self.clause(player, ("choose", "chooses"), |c| {
            let things = c.objects(among);
            let things = things.strip_prefix("all ").unwrap_or(&things);
            let filter = match among {
                Objects::All { filter, .. } | Objects::InZoneOf { filter, .. } => filter,
                _ => crate::Filter::Any,
            };
            let first = typed(filter).unwrap_or(filter);
            let one = c.noun(first, Kind::Permanent).indefinite(Kind::Permanent);
            let one = one.split_once(' ').map_or(one.as_str(), |(_, noun)| noun);
            let each = super::super::words::mana_text(each);
            format!("any number of {things} and pay {each} for each {one} chosen this way")
        })]
    }
}
