//! When a rule change holds, where its sentence says so: "this turn", "as long as".

use super::super::Ctx;
use crate::{
    Amount, Condition, CostedAbilities, Filter, Governed, HandSize, Objects, Players, Quality,
    RuleChange, When, Zone,
};

impl Ctx {
    /// "Face-down spells you cast this turn cost {1} less to cast.", and "Spells you cast this turn
    /// that are black and/or red cost {X} less to cast" of the spells of two colors.
    pub(in crate::render) fn costs_this_turn(
        &mut self,
        rule: &RuleChange,
        duration: crate::Duration,
    ) -> Option<String> {
        // "Spells with the chosen name cost {1} less to cast this turn." says it last.
        if !matches!(rule.what, Governed::SpellCosts { spells, .. }
                if spells != Filter::Chosen(crate::ChosenKind::CardName))
            || duration != crate::Duration::EndOfTurn
        {
            return None;
        }
        let costs = self.rule_change(rule);
        if let Governed::SpellCosts {
            spells: Filter::AnyOf([Filter::ColorWords(_), Filter::ColorWords(_)]),
            ..
        } = rule.what
            && let Some((first, rest)) = costs.split_once(" spells and ")
            && let Some((second, cost)) = rest.split_once(" spells you cast ")
        {
            return Some(format!(
                "spells you cast this turn that are {first} and/or {second} {cost}"
            ));
        }
        Some(costs.replacen(" cost ", " this turn cost ", 1))
    }

    /// Wording for conditional static rules whose condition folds into the clause itself.
    fn special_rule_condition(
        &mut self,
        condition: Option<Condition>,
        rule: &RuleChange,
        text: &str,
    ) -> Option<String> {
        if matches!(
            rule.what,
            Governed::AttackDespiteDefenderAgainst(Players::DefendingPlayer)
        ) && condition == Some(Condition::AttackedYouLastTurn(Players::DefendingPlayer))
        {
            return Some(format!(
                "{} can attack players who attacked you during their last turn as though it \
                 didn't have defender",
                self.objects(Objects::This)
            ));
        }
        // "You may pay {0} rather than pay the cycling cost of the first card you cycle each turn."
        if let Governed::AbilityCosts(cost) = rule.what
            && cost.only == CostedAbilities::FreeCycling
            && condition == Some(Condition::NO_CARD_CYCLED)
        {
            return Some(text.replacen(
                "cycling costs",
                "the cycling cost of the first card you cycle each turn",
                1,
            ));
        }
        if matches!(rule.what, Governed::PlayerBeAttacked)
            && rule.players == Players::EachPlayer
            && let Some(Condition::Not(Condition::Any(deeds))) = condition
        {
            return super::super::conditions::unattackable_unless(deeds);
        }
        if let Some(Condition::Not(Condition::IsPlayer(
            Players::ControllerOf(Objects::AttachedTo),
            among,
        ))) = condition
            && rule.when == When::Never
            && matches!(rule.what, Governed::UntapInUntapStep(Objects::AttachedTo))
        {
            return Some(format!(
                "{text} unless that player is {}",
                self.player(*among)
            ));
        }
        // "Enchanted creature doesn't untap during its controller's untap step if it has a sleep
        // counter on it."
        if let Some(Condition::Is(Objects::AttachedTo, Filter::WithCounter(Some(kind)))) = condition
            && rule.when == When::Never
            && matches!(rule.what, Governed::UntapInUntapStep(Objects::AttachedTo))
        {
            let counter = crate::render::words::with_article(&format!("{} counter", kind.name()));
            return Some(format!("{text} if it has {counter} on it"));
        }
        None
    }

    /// Oracle puts the turn after an opponent's restriction ("your opponents can't cast
    /// spells during your turn"). Other conditions retain the usual "as long as" wording.
    pub(in crate::render) fn rule_condition(
        &mut self,
        condition: Option<Condition>,
        rule: &RuleChange,
        text: String,
    ) -> (Option<Condition>, String) {
        if let Some(special) = self.special_rule_condition(condition, rule, &text) {
            return (None, special);
        }
        // "This creature can't attack or block unless you control another Giant.": a ban on
        // attacking or blocking that is lifted while a condition holds. "This creature can't be
        // blocked unless defending player controls three or more creatures ..." is one too.
        if let Some(Condition::Not(lifted)) = condition
            && (rule.when == When::Never && is_combat_ban(rule.what)
                || matches!(
                    rule.what,
                    Governed::BeBlocked(_) | Governed::CantBeTargetedBySpells { .. }
                ))
        {
            return (None, format!("{text} unless {}", self.condition(*lifted)));
        }
        // "If you revealed a Dragon card or controlled a Dragon as you cast this spell, this spell
        // can't be countered."
        if let Some(condition) = condition
            && rule.when == When::Never
            && matches!(rule.what, Governed::Counter(Objects::This))
        {
            return (None, format!("if {}, {text}", self.condition(condition)));
        }
        // "This creature can't attack during extra turns."
        if condition == Some(Condition::IsExtraTurn) && rule.when == When::Never {
            return (None, format!("{text} during extra turns"));
        }
        // "You can cast spells only during your turn": a ban while it is another player's.
        if condition == Some(Condition::Not(&Condition::TurnOf(Players::You)))
            && rule.when == When::Never
            && rule.players == Players::You
            && matches!(rule.what, Governed::CastSpells(crate::Filter::Any))
        {
            return (None, "you can cast spells only during your turn".to_owned());
        }
        // "This creature can't block if you control an untapped land.": while a permanent is on
        // the battlefield, the ban says "if". Its counters and other zones say "as long as".
        if let Some(asked @ Condition::Compare(Amount::Count(counted), _, Amount::Fixed(_))) =
            condition
            && rule.when == When::Never
            && is_combat_ban(rule.what)
            && matches!(
                counted,
                Objects::All {
                    zone: Zone::Battlefield,
                    ..
                } | Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    ..
                }
            )
        {
            return (None, format!("{text} if {}", self.condition(asked)));
        }
        // "The first creature spell you cast during each of your turns costs {1} less to cast."
        // "The first spell you cast during each of your turns has assist."
        if condition == Some(Condition::TurnOf(Players::You))
            && (matches!(rule.what, Governed::SpellCosts { nth: Some(_), .. })
                || rule.what.first_cast_of().is_some())
        {
            let text = text.replace(" each turn costs", " during each of your turns costs");
            return (
                None,
                text.replace(" each turn has ", " during each of your turns has "),
            );
        }
        // "As long as there are four or more card types among cards in your graveyard, each
        // opponent's maximum hand size is equal to seven minus the number of those card types."
        if let Some(Condition::Compare(among @ Amount::Distinct(Quality::CardType, _), _, _)) =
            condition
            && let Governed::MaximumHandSize(HandSize::SevenMinus(amount)) = rule.what
            && *amount == among
        {
            let whose = self.possessive(rule.players);
            return (
                condition,
                format!(
                    "{whose} maximum hand size is equal to seven minus the number of those card \
                     types"
                ),
            );
        }
        // "During your turn, spells you cast cost {1} less to cast for each ...", "During
        // your turn, you may cast instant and sorcery spells from your graveyard by ...".
        if condition == Some(Condition::TurnOf(Players::You))
            && matches!(
                rule.what,
                Governed::SpellCosts { nth: None, .. }
                    | Governed::CastFromGraveyard { .. }
                    | Governed::CastFromOwnGraveyardExiling(_)
                    | Governed::CastTopOfOwnGraveyardExiling(_)
                    | Governed::CastFromGraveyardForLife(_)
                    | Governed::CastFromAnyGraveyard { .. }
                    | Governed::LinkedCast(_)
                    | Governed::Equip(_)
            )
            && rule.players == Players::You
        {
            return (None, format!("during your turn, {text}"));
        }
        // "Permanents your opponents control can't be turned face up during your turn."
        if condition == Some(Condition::TurnOf(Players::You))
            && matches!(rule.what, Governed::TurnFaceUp(_))
        {
            return (None, format!("{text} during your turn"));
        }
        if matches!(condition, Some(Condition::TurnOf(Players::You)))
            && rule.players == Players::EachOpponent
            && let Some(what) = text.strip_prefix("each opponent can't ")
        {
            return (
                None,
                format!("your opponents can't {what} during your turn"),
            );
        }
        (condition, text)
    }
}

/// Whether `what` bans a creature from attacking or blocking, so that a negated condition on its ability reads "unless".
const fn is_combat_ban(what: Governed) -> bool {
    matches!(
        what,
        Governed::Block(_) | Governed::AttackOrBlock(_) | Governed::Attack(_)
    )
}
