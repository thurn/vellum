//! Templates for pile separations, reselected random targets, and choosing one modification.

use super::Ctx;
use super::filters::Kind;
use super::words::{color_words, list, types, with_article};
use crate::characteristics::BasicLandTypes;
use crate::characteristics::Types;
use crate::continuous::{BlockedBy, Duration, Governed, Modification};
use crate::effect::{ChoiceEffect, Effect, LeftRight, Objects, Players, StackEffect, TargetChange};
use crate::filter::Filter;
use crate::ids::Zone;

/// Whether `among` is one filter for each of the five colors.
fn colors(among: &[Filter]) -> bool {
    among.len() == 5
        && (among.iter()).all(|filter| matches!(filter, Filter::ColorWords(c) if c.is_one()))
}

/// Whether `among` is one filter for each of the five basic land types.
fn basic(among: &[Filter]) -> bool {
    among.len() == 5
        && among.iter().all(|filter| {
            matches!(filter, Filter::SubtypeWord(w) if BasicLandTypes::of_subtype(w.printed()).is_some())
        })
}

impl Ctx {
    /// What every player does with the objects they each chose: "each player chooses from the
    /// lands they control a land of each basic land type, then sacrifices the rest", "each player
    /// reveals their hand, chooses one card of each color from it, then discards all other
    /// nonland cards", or "... Return those lands to their owners' hands".
    pub(super) fn chosen_by_each_together(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let choice = |effect: &Effect| match *effect {
            Effect::Choice(ChoiceEffect::EachPlayerChoosesOneOfEach {
                players: Players::EachPlayer,
                zone,
                among,
                ..
            }) => Some((zone, among)),
            _ => None,
        };
        let land = Filter::Types(Types::LAND);
        match effects {
            [chosen, Effect::Sacrifice(Objects::ExceptThose(rest))]
                if matches!(**rest, Objects::All { filter, .. } if filter == land)
                    && choice(chosen)
                        .is_some_and(|(zone, among)| zone == Zone::Battlefield && basic(among)) =>
            {
                Some(vec![
                    "each player chooses from the lands they control a land of each basic land \
                     type, then sacrifices the rest"
                        .to_owned(),
                ])
            }
            [chosen, Effect::ReturnToHand(Objects::Those)]
                if choice(chosen)
                    .is_some_and(|(zone, among)| zone == Zone::Battlefield && basic(among)) =>
            {
                Some(vec![
                    "each player chooses a land they control of each basic land type".to_owned(),
                    "return those lands to their owners' hands".to_owned(),
                ])
            }
            [
                Effect::Reveal(_),
                chosen,
                Effect::DiscardCards(Objects::ExceptThose(_)),
            ] if choice(chosen)
                .is_some_and(|(zone, among)| zone == Zone::Hand && colors(among)) =>
            {
                Some(vec![
                    "each player reveals their hand, chooses one card of each color from it, \
                     then discards all other nonland cards"
                        .to_owned(),
                ])
            }
            _ => None,
        }
    }

    /// "Each player chooses a land they control of each basic land type", or "each player
    /// chooses one card of each color from their hand".
    pub(super) fn each_player_chooses(
        &mut self,
        players: Players,
        zone: Zone,
        among: &[Filter],
    ) -> String {
        let who = self.player(players);
        if zone == Zone::Hand && colors(among) {
            return format!("{who} chooses one card of each color from their hand");
        }
        if zone == Zone::Battlefield && basic(among) {
            return format!("{who} chooses a land they control of each basic land type");
        }
        let kind = if zone == Zone::Hand {
            Kind::Card(None)
        } else {
            Kind::Permanent
        };
        let each: Vec<String> = (among.iter())
            .map(|&filter| self.noun(filter, kind).indefinite(kind))
            .collect();
        let each = list(&each, "and");
        if zone == Zone::Hand {
            format!("{who} chooses {each} from their hand")
        } else {
            format!("{who} chooses {each} they control")
        }
    }

    /// "Each player separates all nontoken lands they control into two piles. For each player,
    /// one of their piles is chosen by one of their opponents of their choice. Destroy all lands
    /// in the chosen piles. Tap all lands in the other piles."
    pub(super) fn separated_for_opponents(&mut self, among: Filter) -> String {
        let kind = Kind::Permanent;
        let what = self.noun(among, kind).plural(kind);
        let bare = what.strip_prefix("nontoken ").unwrap_or(&what);
        format!(
            "each player separates all {what} they control into two piles. For each player, one \
             of their piles is chosen by one of their opponents of their choice. Destroy all \
             {bare} in the chosen piles. Tap all {bare} in the other piles"
        )
    }

    /// "Copy it, then reselect the targets at random for the spell and the copy. The new targets
    /// can't be you or a permanent you control": the copy's targets and the spell's.
    pub(super) fn reselected_together(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            before @ ..,
            Effect::OnStack(StackEffect::ChangeTargets {
                of: Objects::Those,
                how: TargetChange::ReselectAtRandomExcluding(copys),
            }),
            Effect::OnStack(StackEffect::ChangeTargets {
                of: Objects::Target(_),
                how: TargetChange::ReselectAtRandomExcluding(excluding),
            }),
        ] = effects
        else {
            return None;
        };
        if copys != excluding {
            return None;
        }
        let mut clauses = self.sequence(before);
        let excluded = self.excluded_targets(**excluding);
        let copy = clauses.pop()?;
        clauses.push(format!(
            "{copy}, then reselect the targets at random for the spell and the copy. The new \
             targets can't be {excluded}"
        ));
        Some(clauses)
    }

    /// What "the new targets can't be".
    pub(super) fn excluded_targets(&mut self, excluding: Filter) -> String {
        if excluding == Filter::Whose(&Players::You) {
            return "you or a permanent you control".to_owned();
        }
        let kind = Kind::Permanent;
        with_article(&self.noun(excluding, kind).singular(kind))
    }

    /// "Each defending player divides all creatures without flying they control into a "left" pile
    /// and a "right" pile. Then, for each attacking creature you control, choose "left" or
    /// "right."": the quoted label ends its sentence, so the restriction that follows is joined to
    /// it here.
    pub(super) fn labelled_attackers_restricted(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::Choice(ChoiceEffect::LeftRight(divide @ LeftRight::Divide { .. })),
            Effect::Choice(ChoiceEffect::LeftRight(label @ LeftRight::LabelAttackers { .. })),
            Effect::ChangeRule { rule, duration },
        ] = effects
        else {
            return None;
        };
        let Governed::BlockedBy {
            attackers: Objects::Those,
            by: by @ BlockedBy::OnlyMatchingOrInPile(_),
        } = rule.what
        else {
            return None;
        };
        if *duration != Duration::EndOfCombat {
            return None;
        }
        let divided = self.left_right(*divide);
        let labelled = self.left_right(*label);
        let except = self.blocked_except(by);
        Some(vec![format!(
            "{divided}. Then, {labelled}.\" That creature can't be blocked this combat {except}"
        )])
    }

    /// An instruction of [`LeftRight`]. The choice of a label is left open at its last word, whose
    /// quotation mark stands after what follows it.
    pub(super) fn left_right(&mut self, instruction: LeftRight) -> String {
        match instruction {
            LeftRight::Divide { among } => {
                let creatures = self.noun(among, Kind::Permanent).plural(Kind::Permanent);
                format!(
                    "each defending player divides all {creatures} they control into a \"left\" \
                     pile and a \"right\" pile"
                )
            }
            LeftRight::LabelAttackers { attackers } => {
                let each = self.each_of(attackers);
                format!("for {each}, choose \"left\" or \"right")
            }
        }
    }

    /// "Separate all permanents target player controls into two piles. That player sacrifices all
    /// permanents in the pile of their choice."
    pub(super) fn pile_sacrificed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(
                choice @ ChoiceEffect::SeparatePermanents {
                    whose,
                    among,
                    chooser,
                    ..
                },
            ),
            Effect::Sacrifice(Objects::Those),
        ] = effects
        else {
            return None;
        };
        if chooser != whose {
            return None;
        }
        let permanents = self.noun(*among, Kind::Permanent).plural(Kind::Permanent);
        Some(vec![
            self.choice(choice),
            format!("that player sacrifices all {permanents} in the pile of their choice"),
        ])
    }

    /// "Separate all creatures that player controls into two piles. Only creatures in the pile of
    /// their choice can attack this turn." and "for each defending player, separate all creatures
    /// that player controls into two piles and that player chooses one. Only creatures in the chosen
    /// piles can block this turn."
    pub(super) fn only_piles_in_combat(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(
                choice @ ChoiceEffect::SeparatePermanents {
                    whose,
                    among,
                    chooser,
                    ..
                },
            ),
            Effect::ChangeRule {
                rule,
                duration: Duration::EndOfTurn,
            },
        ] = effects
        else {
            return None;
        };
        let verb = if let Governed::OnlyTheseAttack(Objects::Those) = rule.what {
            "attack"
        } else if let Governed::OnlyTheseBlock(Objects::Those) = rule.what {
            "block"
        } else {
            return None;
        };
        if chooser != whose || rule.players != *whose {
            return None;
        }
        let creatures = self.noun(*among, Kind::Permanent).plural(Kind::Permanent);
        Some(if *whose == Players::EachOpponent {
            vec![
                format!(
                    "for each defending player, separate all {creatures} that player controls into \
                     two piles and that player chooses one"
                ),
                format!("only {creatures} in the chosen piles can {verb} this turn"),
            ]
        } else {
            vec![
                self.choice(choice),
                format!("only {creatures} in the pile of their choice can {verb} this turn"),
            ]
        })
    }

    /// "An opponent separates those cards into two piles. Put all cards from the pile of your
    /// choice onto the battlefield under your control and the rest into their owners' graveyards."
    pub(super) fn separate_objects(
        &mut self,
        (separator, chooser): (Players, Players),
        (chosen_zone, under, other_zone): (Zone, bool, Zone),
    ) -> String {
        // "Separate them into two piles. An opponent chooses one of those piles."
        if separator == Players::You
            && chooser == Players::EachOpponent
            && (chosen_zone, under, other_zone) == (Zone::Hand, false, Zone::Graveyard)
        {
            return "separate them into two piles. An opponent chooses one of those piles. Put \
                    that pile into your hand and the other into your graveyard"
                .to_owned();
        }
        let separator = if separator == Players::EachOpponent {
            "an opponent".to_owned()
        } else {
            self.player(separator)
        };
        let choice = if chooser == Players::You {
            "your choice".to_owned()
        } else {
            format!("{}'s choice", self.player(chooser))
        };
        let destination = |zone| match zone {
            Zone::Battlefield => "onto the battlefield",
            Zone::Graveyard => "into their owners' graveyards",
            Zone::Hand => "into their owners' hands",
            Zone::Exile => "into exile",
            Zone::Library => "into their owners' libraries",
            Zone::Stack
            | Zone::Command
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante => {
                unreachable!("no card puts a pile there")
            }
        };
        let control = if under { " under your control" } else { "" };
        format!(
            "{separator} separates those cards into two piles. Put all cards from the pile of \
             {choice} {}{control} and the rest {}",
            destination(chosen_zone),
            destination(other_zone)
        )
    }

    /// "Until end of turn, target nonland permanent loses all abilities and becomes your choice
    /// of a blue Frog creature with base power and toughness 1/1 or a blue Octopus creature with
    /// base power and toughness 4/4." What every option loses is said once, before the choice.
    pub(super) fn modify_one_of(
        &mut self,
        objects: Objects,
        options: &[&[Modification]],
    ) -> String {
        let who = self.objects(objects);
        let loses =
            if (options.iter()).all(|option| option.contains(&Modification::LoseAllAbilities)) {
                "loses all abilities and "
            } else {
                ""
            };
        let becomes: Vec<String> = (options.iter())
            .map(|option| self.option_becomes(option))
            .collect();
        // The definition check allows only "until end of turn".
        let choices = list(&becomes, "or");
        format!("until end of turn, {who} {loses}becomes your choice of {choices}")
    }

    /// What one option of [`ChoiceEffect::ModifyOneOf`] turns its objects into: "a blue Frog
    /// creature with base power and toughness 1/1".
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "the definition check refuses every other modification"
    )]
    pub(super) fn option_becomes(&mut self, option: &[Modification]) -> String {
        let mut color = Vec::new();
        let mut subtype = Vec::new();
        let mut card_types = Vec::new();
        let mut base = None;
        for &modification in option {
            match modification {
                Modification::SetColorWords(set) => {
                    color.push(color_words(set.read(&self.words)));
                }
                Modification::SetSubtypeWord(word) => {
                    subtype.push(word.read(&self.words).name().to_owned());
                }
                Modification::SetTypes(set) => card_types.extend(types(set)),
                Modification::SetBasePt(power, toughness) => base = Some((*power, *toughness)),
                // Said once before the choice. The definition check refuses the others.
                _ => {}
            }
        }
        let words = [color, subtype, card_types].concat();
        let mut text = with_article(&words.join(" "));
        if let Some((power, toughness)) = base {
            text = format!("{text} with {}", self.base_pt(power, toughness));
        }
        text
    }
}

/// Whether `filter` accepts only lands, which a clause after it then calls "land".
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "no other filter says a card type"
)]
pub(super) fn is_land(filter: Filter) -> bool {
    match filter {
        Filter::Types(types) => types == Types::LAND,
        Filter::All(parts) => parts.iter().any(|&part| is_land(part)),
        _ => false,
    }
}
