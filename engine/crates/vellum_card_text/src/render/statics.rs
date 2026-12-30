//! Wording for static abilities and their conditions.

use crate::{
    Ability, Amount, Comparison, Condition, CostedAbilities, Filter, Governed, HandSize, LayerSpec,
    Modification, Objects, PlayerDesignation, Players, Quality, RuleChange, Types, When, Zone,
    ZoneSet,
};

use super::Ctx;
use super::conditions::own_reduction_condition;
use super::filters::{Kind, MOST_COMMON_COLOR};
use super::words::{how_many, with_article};

impl Ctx {
    /// "Face-down spells you cast this turn cost {1} less to cast.", and "Spells you cast this turn
    /// that are black and/or red cost {X} less to cast" of the spells of two colors.
    pub(super) fn costs_this_turn(
        &mut self,
        rule: &RuleChange,
        duration: crate::Duration,
    ) -> Option<String> {
        if !matches!(rule.what, Governed::SpellCosts { .. })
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
            return super::conditions::unattackable_unless(deeds);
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
        None
    }

    /// Oracle puts the turn after an opponent's restriction ("your opponents can't cast
    /// spells during your turn"). Other conditions retain the usual "as long as" wording.
    pub(super) fn rule_condition(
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
                || matches!(rule.what, Governed::BeBlocked(_)))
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
        if condition == Some(Condition::TurnOf(Players::You))
            && matches!(rule.what, Governed::SpellCosts { nth: Some(_), .. })
        {
            return (
                None,
                text.replace(" each turn costs", " during each of your turns costs"),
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

    /// "Yuna and enchantment creatures you control", or "Dion and other Knights you control":
    /// the object with the ability and a group, one filter that accepts either. Oracle text says
    /// "other" where the object, as printed, is one of the group.
    pub(super) fn this_and_group(&mut self, objects: Objects) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::AnyOf([Filter::OneOf(Objects::This), group]),
        } = objects
        else {
            return None;
        };
        let other = self.face.is_some_and(|face| printed_is(face, *group));
        let group = self.every_object(Zone::Battlefield, *group, true);
        let other = if other { "other " } else { "" };
        Some(format!("{} and {other}{group}", self.this_word()))
    }

    /// "During your turn, you may cast cards exiled with Azula ... Mana of any type can be spent
    /// to cast those spells." ([`Governed::CastExiledWithThis`]).
    fn casts_exiled(
        &mut self,
        condition: Option<Condition>,
        text: String,
        any_mana: bool,
        pay_life: bool,
    ) -> Vec<String> {
        let mut clauses = vec![match condition {
            Some(Condition::TurnOf(Players::You)) => format!("during your turn, {text}"),
            Some(condition) => format!("as long as {}, {text}", self.condition(condition)),
            None => text,
        }];
        if any_mana {
            clauses.push("mana of any type can be spent to cast those spells".to_owned());
        }
        if pay_life {
            clauses.push(super::permissions::PAY_LIFE_FOR_MANA.to_owned());
        }
        clauses
    }

    /// A static ability's clauses: what its continuous effect does, or the rule it changes,
    /// "as long as" its condition holds
    /// ([CR 604.1](https://yawgatog.com/resources/magic-rules/#R6041)).
    #[allow(clippy::too_many_lines)] // One arm per kind of static ability and of condition.
    pub(super) fn static_clauses(&mut self, ability: &Ability) -> Vec<String> {
        let (condition, text) = if let Some(layer) = ability.layer() {
            if ability.defines_own_subtypes() {
                return vec![self.also_subtypes(layer)];
            }
            if layer.is_off_battlefield_self_static() {
                return vec![self.off_battlefield_static(layer)];
            }
            if let Some(text) = self.enchanted_creature_pt(layer) {
                return vec![text];
            }
            if let Some(text) = self.whole_layer(layer) {
                return vec![text];
            }
            let text = self.creature_with_base_pt(layer);
            let mut text = text.unwrap_or_else(|| self.layered_of(layer));
            // "Equipped creature gets +1/+1. It gets an additional +1/+1 as long as equipped
            // creature is a Human."
            if layer.condition.is_some() && self.pumped_already(layer) {
                text = text.replacen(" gets +", " gets an additional +", 1);
            }
            (layer.condition, text)
        } else if let Some(rule) = ability.rule()
            && ability.condition().is_none()
            && ability.zones().contains(Zone::Battlefield)
            && let Some(text) = self.affinity_for_spells(rule)
        {
            (None, text)
        } else if let Some(rule) = ability.rule() {
            // A spell's own ability, "This spell costs {1} less to cast for each creature on
            // the battlefield.", which works on the stack (CR 113.6).
            let text = if let Governed::SpellCosts { spells, change, .. } = rule.what
                && ability.zones().includes(ZoneSet::STACK)
                && !ability.zones().contains(Zone::Battlefield)
            {
                self.own_spell_cost(spells, change)
            } else if matches!(rule.what, Governed::GetCounters(_)) {
                // "Additional" counters are those after what a resolving effect gave.
                self.rule_change(rule)
                    .replacen("get additional ", "get ", 1)
            } else {
                self.rule_change(rule)
            };
            self.rule_condition(ability.condition().copied(), rule, text)
        } else if let Some(play) = ability.graveyard_play() {
            (
                None,
                self.graveyard_play(play, ability.plays_from_outside()),
            )
        } else if let Some(among) = ability.plays_among_graveyards() {
            (None, self.play_among_graveyards(among))
        } else if let Some(terms) = ability.graveyard_cast_terms() {
            (None, self.cast_from_graveyard_each_turn_paying(terms))
        } else if let Some(spells) = ability.graveyard_cast() {
            let says = ability.graveyard_cast_says();
            (None, self.cast_from_graveyard_each_turn(*spells, says))
        } else if ability.grants_each_type_from_graveyard() {
            (
                None,
                "during each of your turns, you may play a land and cast a permanent spell of each \
                 permanent type from your graveyard"
                    .to_owned(),
            )
        } else if let Some(quality) = ability.bands_with() {
            let noun = self.noun(*quality, Kind::Permanent).plural(Kind::Permanent);
            (None, format!("bands with other {noun}"))
        } else if ability.is_any_number_in_deck() {
            let name = self.face.map_or(self.this.as_str(), |face| face.name);
            (
                None,
                format!("a deck can have any number of cards named {name}"),
            )
        } else if let Some(copies) = ability.deck_limit() {
            let name = self.face.map_or(self.this.as_str(), |face| face.name);
            let copies = super::words::number(copies);
            (
                None,
                format!("a deck can have up to {copies} cards named {name}"),
            )
        } else if let Some(count) = ability.deck_colors_marked() {
            let count = super::words::number(count);
            (
                None,
                format!("as you create your deck, circle {count} of the colors below"),
            )
        } else if ability.is_only_for_ante() {
            (
                None,
                "remove this card from your deck before playing if you're not playing for ante"
                    .to_owned(),
            )
        } else if ability.forbids_spending_mana() {
            (None, "you can't spend mana to cast this spell".to_owned())
        } else if let Some(types) = ability.spends_only_mana_from() {
            let sources = self.noun(Filter::Types(types), Kind::Permanent);
            let sources = sources.plural(Kind::Permanent);
            (
                None,
                format!("spend only mana produced by {sources} to cast this spell"),
            )
        } else if ability.spends_only_mana_from_basic_lands() {
            (
                None,
                "spend only mana produced by basic lands to cast this spell".to_owned(),
            )
        } else if ability.self_play_zone() == Some(Zone::Graveyard)
            && ability.condition() == Some(&Condition::DISCARDED_THIS_TURN)
        {
            (None, super::card::MAYHEM_LAND.to_owned())
        } else if let Some(mut text) = super::card::self_cast_line(ability) {
            if let Some(only) = self.face.and_then(|face| face.cast_only_from)
                && ability.self_cast_zone() == Some(only)
            {
                text.push_str(", but not from anywhere else");
            }
            (ability.condition().copied(), text)
        } else if ability.permits_cast_while_searching() {
            (
                None,
                "while you're searching your library, you may cast this card from your library"
                    .to_owned(),
            )
        } else {
            (None, String::new())
        };
        if let Some(rule) = ability.rule()
            && let Governed::CastExiledWithThis {
                any_mana, pay_life, ..
            } = rule.what
        {
            return self.casts_exiled(condition, text, any_mana, pay_life);
        }
        let text = if condition.is_some()
            && (ability.rule()).is_some_and(|rule| matches!(rule.what, Governed::UmbraArmor(_)))
        {
            format!("{} has {text}", self.this)
        } else {
            text
        };
        // "As long as The Ur-Sphinx is in the command zone or on the battlefield, other Sphinx spells
        // you cast cost {1} less to cast.": the card can't be a spell in either zone.
        if ability.zones() == ZoneSet::COMMAND_OR_BATTLEFIELD {
            let here = format!(
                "as long as {} is in the command zone or on the battlefield",
                self.this
            );
            return vec![format!("{here}, other {text}")];
        }
        // "As long as this card is in your graveyard and you control an Island, creatures you control
        // have flying.": where the ability works, which no condition of its says.
        if ability.layer().is_some() && ability.zones() == ZoneSet::GRAVEYARD {
            let here = format!("as long as {} is in your graveyard", self.this);
            return vec![match condition {
                Some(condition) => format!("{here} and {}, {text}", self.condition(condition)),
                None => format!("{here}, {text}"),
            }];
        }
        // "As long as Torrent of Lava is on the stack, each creature has [ability].": the same of a
        // spell.
        if ability.zones() == ZoneSet::STACK
            && condition.is_none()
            && (ability.layer()).is_some_and(|layer| matches!(layer.affected, Objects::All { .. }))
        {
            return vec![format!("as long as {} is on the stack, {text}", self.this)];
        }
        match condition {
            // "This spell costs {3} less to cast if you control a creature with power 4 or
            // greater.": a spell's own cost change, which works on the stack, with its condition
            // after it.
            Some(condition)
                if ability.rule().is_some_and(|rule| {
                    matches!(rule.what, crate::Governed::SpellCosts { .. })
                }) && ability.zones().includes(ZoneSet::STACK)
                    && !ability.zones().contains(Zone::Battlefield) =>
            {
                let condition = (super::paid::while_casting(&condition)).map_or_else(
                    || own_reduction_condition(condition, self.condition(condition)),
                    str::to_owned,
                );
                vec![format!("{text} if {condition}")]
            }
            // See `sets_base_pt_alone` for the exception.
            Some(
                condition @ Condition::Compare(
                    Amount::UnspentMana(_)
                    | Amount::Count(Objects::InZoneOf {
                        zone: Zone::Graveyard,
                        ..
                    }),
                    _,
                    Amount::Fixed(_),
                ),
            ) if (ability.layer()).is_some_and(|layer| !sets_base_pt_alone(layer))
                // A quoted ability ends the sentence, so Oracle says the condition first.
                && !text.ends_with('"') =>
            {
                vec![format!("{text} as long as {}", self.condition(condition))]
            }
            // "During turns other than yours, Midnight Mangler is an artifact creature."
            Some(Condition::Not(&Condition::TurnOf(Players::You))) if ability.layer().is_some() => {
                vec![format!("during turns other than yours, {text}")]
            }
            // "This creature gets -2/-2 as long as black is the most common color ...".
            Some(condition @ Condition::MostCommonColor(_)) if ability.layer().is_some() => {
                vec![format!("{text} as long as {}", self.condition(condition))]
            }
            // "Enchanted creature gets +3/+3 unless it shares a color with the most common ...".
            Some(Condition::Not(&Condition::Is(objects, Filter::SharesMostCommonColor)))
                if (ability.layer()).is_some_and(|layer| layer.affected == objects) =>
            {
                vec![format!(
                    "{text} unless it shares a color with {MOST_COMMON_COLOR}"
                )]
            }
            // "During your turn, this creature has first strike and deathtouch." and "During your
            // turn, you may play cards ... from exile."
            Some(Condition::TurnOf(Players::You))
                if ability.layer().is_some()
                    || (ability.rule()).is_some_and(|rule| {
                        matches!(
                            rule.what,
                            Governed::PlayFromExile { .. } | Governed::CastFromExile { .. }
                        )
                    }) =>
            {
                vec![format!("during your turn, {text}")]
            }
            // "During your end step, Warrior tokens you control have ..."
            Some(condition @ Condition::During { .. }) if ability.layer().is_some() => {
                let when = self.turn_point(condition).unwrap_or_default();
                vec![format!("{when}, {text}")]
            }
            Some(condition @ Condition::Holds(_, PlayerDesignation::CitysBlessing)) => {
                vec![format!("{text} as long as {}", self.condition(condition))]
            }
            // "As long as this creature is on the battlefield, it's a land in addition to its
            // other types": the object names itself in the condition, and "it" after.
            Some(Condition::OnBattlefield(Objects::This))
                if ability.layer().is_some() && text.starts_with(&format!("{} is ", self.this)) =>
            {
                let rest = &text[self.this.len() + " is ".len()..];
                vec![format!(
                    "as long as {} is on the battlefield, it's {rest}",
                    self.this
                )]
            }
            // "During your turn, as long as Cloud is equipped, it has double strike."
            Some(Condition::All(&[Condition::TurnOf(Players::You), rest]))
                if ability.layer().is_some()
                    || (ability.rule())
                        .is_some_and(|rule| matches!(rule.what, Governed::Player(_))) =>
            {
                let text = self.while_condition(ability, rest, &text);
                vec![format!("during your turn, {text}")]
            }
            Some(condition) => vec![self.while_condition(ability, condition, &text)],
            None => vec![text],
        }
    }

    /// `text`, what a static ability that lets you play cards says, under its condition: "during
    /// your turn, you may play cards from your graveyard".
    pub(super) fn under_condition(&mut self, ability: &Ability, text: String) -> String {
        match ability.condition().copied() {
            Some(Condition::TurnOf(Players::You)) => format!("during your turn, {text}"),
            Some(condition) => self.while_condition(ability, condition, &text),
            None => text,
        }
    }

    /// A static ability and a rule change about the same object under the same condition,
    /// which Oracle text says as one sentence: "As long as [condition], this creature gets
    /// +1/+0 and can't be blocked."
    pub(super) fn conditional_layer_and_rule(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        if let Some((rule, layer)) = before.rule().zip(ability.layer()) {
            return self.conditional_rule_and_layer(before, rule, layer);
        }
        let (layer, rule) = before.layer().zip(ability.rule())?;
        let condition = layer.condition?;
        if ability.condition() != Some(&condition)
            || !matches!(layer.affected, Objects::This | Objects::AttachedTo)
        {
            return None;
        }
        self.begin(&[], None);
        let who = self.modified_objects(layer.affected);
        let second = self.rule_change(rule);
        let rest = second
            .strip_prefix(&who)
            .filter(|rest| rest.starts_with(' '))?;
        let condition = self.condition(condition);
        let first = self.layered(layer);
        // "As long as equipped creature is attacking, it has first strike and ...": the
        // condition names it first.
        let first = match first.strip_prefix(&who) {
            Some(rest) if layer.affected == Objects::AttachedTo && condition.starts_with(&who) => {
                format!("it{rest}")
            }
            _ => first,
        };
        Some(super::words::sentence(&format!(
            "as long as {condition}, {first} and{rest}"
        )))
    }

    /// [`Ctx::conditional_layer_and_rule`] with the rule change first: "As long as The Aetherspark
    /// is attached to a creature, The Aetherspark can't be attacked and has "...".".
    fn conditional_rule_and_layer(
        &mut self,
        before: &Ability,
        rule: &RuleChange,
        layer: &LayerSpec,
    ) -> Option<String> {
        let condition = layer.condition?;
        if before.condition() != Some(&condition) || layer.affected != Objects::This {
            return None;
        }
        self.begin(&[], None);
        let who = self.modified_objects(layer.affected);
        let has = self.layered(layer);
        let has = has
            .strip_prefix(&who)
            .filter(|rest| rest.starts_with(' '))?;
        let condition = self.condition(condition);
        let first = self.rule_change(rule);
        Some(super::words::sentence(&format!(
            "as long as {condition}, {first} and{has}"
        )))
    }

    /// Whether another ability of the card changes the power and toughness of what `layer`
    /// affects whatever the state of the game.
    fn pumped_already(&self, layer: &LayerSpec) -> bool {
        let pumps = |modifications: &[Modification]| {
            (modifications.iter()).any(|one| matches!(one, Modification::ModifyPt(..)))
        };
        pumps(layer.modifications)
            && self.face.is_some_and(|face| {
                face.abilities.iter().any(|other| {
                    other.condition().is_none()
                        && other.layer().is_some_and(|base| {
                            base.condition.is_none()
                                && base.affected == layer.affected
                                && pumps(base.modifications)
                        })
                })
            })
    }

    /// `text` of a static ability with the condition it holds under: "as long as you control an
    /// artifact, this creature has flying", and "it" where the condition names the object first.
    fn while_condition(&mut self, ability: &Ability, condition: Condition, text: &str) -> String {
        if let Some(text) = self.said_of_crewed_vehicle(ability, condition, text) {
            return text;
        }
        let layered = ability.layer().is_some();
        let condition = if layered {
            self.lasting_condition(condition)
        } else {
            self.condition(condition)
        };
        // "If there are two or more instant and/or sorcery cards in your graveyard, this spell can't
        // be countered."
        if (ability.rule())
            .is_some_and(|rule| matches!(rule.what, Governed::Counter(Objects::This)))
        {
            return format!("if {condition}, {text}");
        }
        // A restriction or requirement is said "if": "this creature doesn't untap during your
        // untap step if you control a Reflection", "attacks each combat if able if ...",
        // "can't be blocked if an artifact entered the battlefield under your control this
        // turn".
        let asked_if = text.ends_with("doesn't untap during your untap step")
            || text.ends_with("attacks each combat if able")
            || text.ends_with("can't be blocked") && condition.starts_with("an artifact entered ");
        if asked_if {
            // The sentence has just named the permanent: "... if it has a depletion counter".
            let condition = match condition.strip_prefix(&self.this) {
                Some(rest) if rest.starts_with(" has ") => format!("it{rest}"),
                _ => condition,
            };
            return format!("{text} if {condition}");
        }
        // "This creature can't be blocked if you had another Cleric, Rogue, Warrior, or Wizard enter
        // the battlefield under your control this turn" (Nimble Trapfinder).
        if text.ends_with("can't be blocked")
            && condition.starts_with("another ")
            && let Some((what, rest)) =
                condition.split_once(" entered the battlefield under your control ")
        {
            return format!(
                "{text} if you had {what} enter the battlefield under your control {rest}"
            );
        }
        // "You can't play lands if this creature was cast this turn."
        if condition.ends_with(" was cast this turn") {
            return format!("{text} if {condition}");
        }
        if condition.starts_with("any player controls ") {
            return format!("{text} as long as {condition}");
        }
        // "As long as enchanted creature is red, it gets +1/+1": the condition has named it.
        let host = (ability.layer())
            .and_then(|layer| (layer.affected == Objects::AttachedTo).then(|| self.attached_to()));
        let subject = host.unwrap_or_else(|| self.this.clone());
        let names_source = layered && condition.starts_with(&subject);
        let rest = text
            .strip_prefix(&subject)
            .filter(|rest| names_source && rest.starts_with(' '));
        match rest {
            Some(rest) => match rest.strip_prefix(" is ") {
                Some(is) => format!("as long as {condition}, it's {is}"),
                None => format!("as long as {condition}, it{rest}"),
            },
            None => format!("as long as {condition}, {text}"),
        }
    }

    /// What a continuous effect does, where the ability it gives tokens names each of them:
    /// "Warrior tokens you control have "This token can't be sacrificed.""
    fn layered_of(&mut self, layer: &LayerSpec) -> String {
        let of_tokens = matches!(
            layer.affected,
            Objects::All { filter, .. }
                if filter.conjunction().is_some_and(|parts| parts.contains(&Filter::Token))
        );
        if !of_tokens {
            return self.layered(layer);
        }
        let this = std::mem::replace(&mut self.this, "this token".to_owned());
        let text = self.layered(layer);
        self.this = this;
        text
    }

    /// A continuous effect's condition: "as long as this creature has three or more +1/+1
    /// counters on it", where an "if" says "there are three or more +1/+1 counters on this
    /// creature".
    pub(super) fn lasting_condition(&mut self, condition: Condition) -> String {
        if let Condition::Compare(
            Amount::Counters(Objects::This, kind),
            Comparison::AtLeast,
            Amount::Fixed(n),
        ) = condition
            && n > 1
        {
            format!(
                "{} has {} {} counters on it",
                self.this_word(),
                how_many(Comparison::AtLeast, n),
                kind.name()
            )
        } else if let Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtLeast,
            Amount::Plus(n, &Amount::StartingLife(Players::You)),
        ) = condition
        {
            // An "if" says "you have at least 7 life more than your starting life total".
            format!("your life total is at least {n} greater than your starting life total")
        } else {
            self.condition(condition)
        }
    }

    /// "This Vehicle is an artifact creature": a noncreature artifact that becomes a creature
    /// and nothing more says both its card types.
    pub(super) fn becomes_artifact_creature(&self, layer: &LayerSpec) -> Option<String> {
        let artifact = self.face.is_some_and(|face| {
            face.types.contains(Types::ARTIFACT) && !face.types.contains(Types::CREATURE)
        });
        (artifact
            && layer.affected == Objects::This
            && matches!(layer.modifications, [Modification::AddTypes(added)]
                if *added == Types::CREATURE || *added == Types::ARTIFACT.union(Types::CREATURE)))
        .then(|| format!("{} is an artifact creature", self.this_word()))
    }

    /// "As long as [name] isn't on the battlefield, it's a 1/1 Insect creature in
    /// addition to its other types."
    pub(super) fn off_battlefield_static(&mut self, layer: &LayerSpec) -> String {
        let name = self.this.clone();
        let text = creature_description(layer, &self.words).map_or_else(
            || {
                let saved = self.this_is_it;
                self.this_is_it = true;
                let text = self.layered(layer);
                self.this_is_it = saved;
                text
            },
            |creature| {
                format!(
                    "it's {} in addition to its other types",
                    with_article(&creature)
                )
            },
        );
        format!("as long as {name} isn't on the battlefield, {text}")
    }

    /// "This creature is also a Cleric, Rogue, Warrior, and Wizard", a characteristic-defining
    /// ability of its own subtypes.
    fn also_subtypes(&mut self, layer: &LayerSpec) -> String {
        if layer.modifications == [Modification::AddEveryNonbasicLandType] {
            return format!("{} is every nonbasic land type", self.this);
        }
        let names: Vec<_> = (layer.modifications.iter())
            .filter_map(|modification| match modification {
                Modification::AddSubtypeWord(word) => Some(word.read(&self.words).name()),
                _ => None,
            })
            .collect();
        let list = match names.as_slice() {
            [] => unreachable!("such an ability adds a subtype"),
            [one] => with_article(one),
            [first, second] => format!("{} and {second}", with_article(first)),
            [first, middle @ .., last] => {
                let middle = middle.iter().map(|name| format!(", {name}"));
                format!(
                    "{}{}, and {last}",
                    with_article(first),
                    middle.collect::<String>()
                )
            }
        };
        format!("{} is also {list}", self.this)
    }
}

/// Whether `face`, as printed, has the card types and subtypes `filter` asks for. Who controls
/// it is no question: the object with the ability is yours.
fn printed_is(face: &crate::Face, filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        filters.iter().all(|&filter| printed_is(face, filter))
    } else if let Filter::Types(types) = filter {
        face.types.intersects(types)
    } else if let Filter::SubtypeWord(word) = filter {
        let none = crate::Words::NONE;
        face.subtypes.read(&none).contains(word.read(&none))
    } else {
        matches!(filter, Filter::Whose(Players::You))
    }
}

/// Whether all `layer` does is set a base power and toughness, which Oracle text says after a
/// condition on the cards in a graveyard: "As long as there are eight or more cards in your
/// graveyard, Doc Ock has base power and toughness 8/8." Any other change comes before it.
const fn sets_base_pt_alone(layer: &LayerSpec) -> bool {
    matches!(layer.modifications, [Modification::SetBasePt(..)])
}

/// Combine the power, toughness and subtype of an added creature type into one noun.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "any other modification goes through the general static ability renderer"
)]
fn creature_description(layer: &LayerSpec, words: &crate::Words) -> Option<String> {
    let mut adds_creature = false;
    let mut subtype = None;
    let mut pt = None;
    for &modification in layer.modifications {
        match modification {
            Modification::AddTypes(types) if types == Types::CREATURE && !adds_creature => {
                adds_creature = true;
            }
            Modification::AddSubtypeWord(word) if subtype.is_none() => {
                subtype = Some(word.read(words).name());
            }
            Modification::SetBasePt(&Amount::Fixed(power), &Amount::Fixed(toughness))
                if pt.is_none() =>
            {
                pt = Some(format!("{power}/{toughness}"));
            }
            _ => return None,
        }
    }
    if !adds_creature {
        return None;
    }
    let mut description = String::new();
    if let Some(pt) = pt {
        description.push_str(&pt);
        description.push(' ');
    }
    if let Some(subtype) = subtype {
        description.push_str(subtype);
        description.push(' ');
    }
    description.push_str("creature");
    Some(description)
}

/// Whether `what` bans a creature from attacking or blocking, so that a negated condition on its ability reads "unless".
const fn is_combat_ban(what: Governed) -> bool {
    matches!(
        what,
        Governed::Block(_) | Governed::AttackOrBlock(_) | Governed::Attack(_)
    )
}
