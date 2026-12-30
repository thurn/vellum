//! What a [`TargetSpec`] says: "target creature", "up to one other target nonland
//! permanent", or the bare noun after "Enchant".

use super::super::Ctx;
use super::super::words::{colors, number, types as type_names};
use super::super::zone_moves::put_there;
use super::{Filter, Kind, Noun, Suffix, TargetKind, TargetSpec, Zone, in_stack, list};
use crate::effect::{Amount, Players, Quality};
use crate::filter::Stat;
use crate::{ChosenKind, CounterKind, PerPlayer, TriggerEvent, Types};

const INSTANT_OR_SORCERY: Types = Types::INSTANT.union(Types::SORCERY);

impl Ctx {
    /// The target of "when this enters, for each isolation counter on it, exile up to one target
    /// nonland permanent": the trigger has said how many ([`enters_counting`]), so each is "up to
    /// one".
    fn for_each_one(&self, spec: TargetSpec) -> TargetSpec {
        let counted = (self.trigger)
            .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::EntersCounting(_)));
        TargetSpec {
            up_to_carried: spec.up_to_carried && !counted,
            ..spec
        }
    }

    /// The clauses of `effect`, after "choose any target, then choose another target for each
    /// time this spell was kicked" where its one target is such
    /// ([`TargetSpec::counts_kicks`]). The effect then says "them".
    pub(in crate::render) fn effect_after_choosing(
        &mut self,
        effect: &crate::Effect,
    ) -> Vec<String> {
        let spec = match self.targets[..] {
            [spec] if spec.counts_kicks() => spec,
            _ => return self.effect(effect),
        };
        let noun = if spec.kind == TargetKind::PermanentOrPlayer
            && spec.filter == TargetSpec::any_target().filter
        {
            "target".to_owned()
        } else {
            self.noun(spec.filter, Kind::Permanent)
                .singular(Kind::Permanent)
        };
        let (first, another) = if noun == "target" {
            ("any target".to_owned(), "another target".to_owned())
        } else {
            (format!("target {noun}"), format!("another target {noun}"))
        };
        self.mentioned[0] = true;
        let mut clauses = self.effect(effect);
        clauses.insert(
            0,
            format!("choose {first}, then choose {another} for each time this spell was kicked"),
        );
        clauses
    }

    /// What one instance of the word "target" says, such as "target creature", "up to one
    /// other target nonland permanent" or "two target players"
    /// ([CR 115.1](https://yawgatog.com/resources/magic-rules/#R1151)).
    pub(in crate::render) fn target_phrase(&mut self, spec: TargetSpec) -> String {
        // "Any target chosen at random": the words follow the phrase that would name the
        // target its controller chooses.
        let mut phrase = self.chosen_phrase(TargetSpec {
            random: false,
            ..spec
        });
        if spec.random {
            phrase.push_str(" chosen at random");
        }
        phrase
    }

    /// [`Self::target_phrase`] of a target that its controller chooses.
    #[allow(clippy::too_many_lines, reason = "one arm per target kind")]
    fn chosen_phrase(&mut self, spec: TargetSpec) -> String {
        let spec = self.for_each_one(spec);
        let (kind, prefix) = match spec.kind {
            TargetKind::Permanent
            | TargetKind::PermanentOrPlayer
            | TargetKind::PermanentOrOpponent
            | TargetKind::DamagedPermanentOrPlayer => (Kind::Permanent, before_planeswalker(spec)),
            TargetKind::Spell | TargetKind::SpellOrAbility => (Kind::Spell, ""),
            TargetKind::SpellOrPermanent => (Kind::Permanent, "spell or "),
            TargetKind::SpellOrTriggeredAbility => (Kind::Spell, "triggered ability or "),
            TargetKind::GraveyardCard => (Kind::Card(Some(Zone::Graveyard)), ""),
            TargetKind::GraveyardOrExiledCard => return self.graveyard_or_exiled(spec),
            TargetKind::PermanentOrGraveyardCard => return self.permanent_or_graveyard(spec),
            TargetKind::SpellPermanentOrGraveyardCard => return self.any_of_three_zones(spec),
            TargetKind::PermanentOrExiledCard => return self.permanent_or_exiled(spec),
            TargetKind::ExiledCard if spec.with_this => (Kind::Card(Some(Zone::Exile)), ""),
            TargetKind::ExiledCard => (Kind::Card(Some(Zone::Exile)), "exiled "),
            TargetKind::AnteCard => (Kind::Card(Some(Zone::Ante)), ""),
            TargetKind::Player => (Kind::Player, ""),
            TargetKind::Ability
            | TargetKind::ActivatedAbility
            | TargetKind::LoyaltyAbility
            | TargetKind::TriggeredAbility => (
                Kind::Ability(spec.kind.abilities().expect("an ability")),
                "",
            ),
        };
        if let Some(&amount) = spec.up_to_amount {
            // An activated ability says when X is counted (CR 601.2c, CR 602.2b).
            if self.ability.map(|ability| ability.kind()) == Some(crate::AbilityKind::Activated) {
                self.announce_x(amount);
            } else {
                self.x_is = Some(self.amount(amount));
            }
        }
        if let Some(whole) = self.whole_phrase(spec) {
            return whole;
        }
        let several =
            spec.several() && spec.per == PerPlayer::No && !spec.is_one_of_each_card_type();
        let (prefix, named) = if let Some(name) = self.spell_or_permanent(spec, several) {
            ("", name)
        } else {
            let mut noun = self.noun(spec.filter, kind);
            if spec.kind == TargetKind::GraveyardCard {
                noun.graveyard_last();
                if noun.names_graveyard()
                    && let Some(put_there) = put_there(spec.filter, several)
                {
                    noun.suffix(put_there);
                }
            }
            if spec.kind == TargetKind::AnteCard {
                noun.suffix("in the ante".to_owned());
            }
            self.together(&mut noun, spec);
            // A card "for each opponent" comes from that opponent's graveyard.
            let theirs = spec.whose_carried || spec.per != PerPlayer::No;
            if theirs && spec.kind == TargetKind::GraveyardCard {
                let whose = match spec.per {
                    PerPlayer::Graveyard => "that graveyard",
                    _ => "that player's graveyard",
                };
                noun.suffix(format!("from {whose}"));
            } else if spec.whose_carried {
                // The player a trigger on one creature's attack or block carries is the defending
                // player (see CR 508.5). A trigger that says which player it attacks, "attacks
                // the monarch", has named them already.
                let attacks = self.reflexive_defending_player
                    || (self.trigger).is_some_and(|trigger| {
                        trigger.records_defending_player() && trigger.whose == Players::EachPlayer
                    });
                let who = ["that player", "defending player"][usize::from(attacks)];
                noun.before_with(format!("{who} controls"));
            }
            if spec.attacking_carried {
                noun.suffix("that's attacking that player".to_owned());
            }
            if spec.chosen_by_opponent == Some(crate::OpponentsChoice::TheyControl) {
                noun.suffix("of an opponent's choice they control".to_owned());
            } else if spec.chosen_by_opponent.is_some() && spec.kind == TargetKind::GraveyardCard {
                noun.before_graveyard("of an opponent's choice".to_owned());
            } else if spec.chosen_by_opponent.is_some() {
                noun.suffix("of an opponent's choice".to_owned());
            } else if self.beside_opponents_choice(spec) {
                noun.suffix("of your choice".to_owned());
            }
            if spec.chosen_by_carried == Some(crate::CarriedChoice::ItsController) {
                noun.suffix("of their choice".to_owned());
            } else if spec.chosen_by_carried == Some(crate::CarriedChoice::CarriedPlayer) {
                noun.before_opponents("of that player's choice".to_owned());
                if let Some(slot) = noun
                    .suffixes
                    .iter_mut()
                    .find(|s| s.text(false) == "an opponent controls")
                {
                    *slot = Suffix::Fixed("that one of your opponents controls".to_owned());
                }
            }
            if spec.with_this && spec.kind == TargetKind::ExiledCard {
                noun.suffix(format!("exiled with {}", self.this));
            }
            different(&mut noun, spec);
            let named = if several {
                noun.phrase_joined(kind, true, "and/or")
            } else {
                noun.singular(kind)
            };
            (prefix, named)
        };
        // "Return another target creature card": than the one that died.
        let of_the_dead = spec.other_than_that && spec.kind == TargetKind::GraveyardCard;
        // "That player controls" of a player target is distinct only so that the rules link
        // the two: a permanent is never "another" than a player.
        let follows_player = spec.controlled_by_target.is_some_and(|of| {
            (self.targets.get(usize::from(of)))
                .is_some_and(|first| first.kind == TargetKind::Player)
        });
        // Nor is an opponent's permanent "another" than one of yours.
        let apart = follows_player
            || (spec
                .shares_card_type_with
                .or(spec.at_most_target.map(|(_, of)| of)))
            .is_some_and(|of| {
                (self.targets.get(usize::from(of))).is_some_and(|first| {
                    is_whose(first.filter, &Players::You)
                        && is_whose(spec.filter, &Players::EachOpponent)
                })
            });
        let second = spec.distinct && (self.wording).is_some_and(|w| w.calls_it_second());
        let other = match spec.other || (spec.distinct && !apart) || of_the_dead {
            true if spec.count == 1 && !spec.optional && second => "a second ",
            true if spec.count == 1 && !spec.optional => "another ",
            true => "other ",
            false => "",
        };
        let count = how_many(spec);
        let beside = match prefix {
            "opponent or " => "",
            _ => beside_the_filter(spec, several),
        };
        // "From a single graveyard" follows the noun, and one target per opponent is worded
        // by the whole phrase.
        // "Cards from their graveyard", of the target player before it.
        let named = self.whose_targets(spec, named, of_the_dead);
        if spec.per != PerPlayer::No {
            let up_to = if spec.one_each() { "" } else { "up to one " };
            let controls = if spec.kind == TargetKind::GraveyardCard {
                ""
            } else {
                " that player controls"
            };
            return format!("{up_to}{other}target {named}{controls}");
        }
        // "With a single target" (see CR 115.9a).
        let single = if spec.single_target {
            " with a single target"
        } else {
            ""
        };
        format!("{count}{other}target {prefix}{named}{beside}{single}")
    }

    /// Whether an opponent chooses another target like `spec`: "target creature of your choice"
    /// comes before "target creature of an opponent's choice".
    fn beside_opponents_choice(&self, spec: TargetSpec) -> bool {
        let theirs = TargetSpec {
            chosen_by_opponent: Some(crate::OpponentsChoice::Any),
            ..spec
        };
        self.targets.contains(&theirs)
    }

    /// `named` with the words that say whose permanents or cards the targets may be.
    fn whose_targets(&mut self, spec: TargetSpec, named: String, of_the_dead: bool) -> String {
        if spec.other_than_that && !of_the_dead {
            let that = self.objects(crate::Objects::TriggeredOn);
            format!("{named} other than {that}")
        } else if spec.owned_by_target.is_some() {
            format!("{named} from their graveyard")
        } else if let Some(of) = spec.controlled_by_target {
            // After "target player or planeswalker", "that player" does not name them both.
            let either = (self.targets.get(usize::from(of)))
                .is_some_and(|first| first.kind.permanent_or_player());
            let who = if either {
                "that player or that planeswalker's controller"
            } else {
                "that player"
            };
            // "Onto another target creature with the same controller": of a first permanent
            // that the text says nothing of the controller of.
            let unsaid = (self.targets.get(usize::from(of))).is_some_and(|first| {
                first.kind == TargetKind::Permanent && first.filter == spec.filter
            });
            if unsaid && spec.distinct {
                format!("{named} with the same controller")
            } else {
                format!("{named} {who} controls")
            }
        } else if spec.controlled_by_opponent_of_target.is_some() {
            format!("{named} their opponents control")
        } else if let Some(of) = spec.attached_to_target {
            format!("{named} attached to that {}", self.host_noun(of))
        } else if spec.shares_card_type_with.is_some() || spec.shares_card_type_with_that {
            format!("{named} that shares a card type with it")
        } else if let Some((Stat::ManaValue, _)) = spec.at_most_target {
            format!("{named} with equal or lesser mana value")
        } else if let Some((stat, of)) = spec.at_most_target {
            let stat = stat.name();
            // Only creatures have power.
            let earlier = match spec.at_most_target {
                Some((Stat::Power, _)) => "creature".to_owned(),
                _ => self.host_noun(of).to_string(),
            };
            format!("{named} with {stat} less than or equal to that {earlier}'s {stat}")
        } else if let Some(of) = spec.blocked_this_turn_by_target {
            match self.targets.get(usize::from(of)).copied() {
                Some(blocker) => {
                    let who = self.target_phrase(blocker);
                    format!("{named} that {who} blocked this turn")
                }
                None => named,
            }
        } else if spec.kind == TargetKind::GraveyardCard && spec.same_owner {
            format!("{named} from a single graveyard")
        } else {
            named
        }
    }

    /// The phrase of the `n`th target where the text counts the targets: "1 damage to any target,
    /// 2 damage to another target, and 3 damage to a third target". With only two of them, the
    /// second is "any other target". Three creatures are counted the same way.
    pub(in crate::render) fn counted_target(&self, n: crate::SpecIx) -> Option<String> {
        let [first, later @ ..] = self.targets else {
            return None;
        };
        let noun = if *first == TargetSpec::any_target() {
            ""
        } else if *first == TargetSpec::creature() {
            " creature"
        } else {
            return None;
        };
        if later.len() != 2 || !(later.iter()).all(|spec| *spec == first.distinct()) {
            return None;
        }
        match n.index() {
            1 => Some(format!("another target{noun}")),
            2 => Some(format!("a third target{noun}")),
            _ => None,
        }
    }

    /// What "attached to that" names: the permanent of the earlier spec at `of`.
    fn host_noun(&self, of: u8) -> &'static str {
        let creature = (self.targets.get(usize::from(of)))
            .is_some_and(|host| host.filter == Filter::Types(crate::Types::CREATURE));
        if creature { "creature" } else { "permanent" }
    }

    /// The phrases that are worded whole, apart from a noun for the filter.
    fn whole_phrase(&mut self, spec: TargetSpec) -> Option<String> {
        // Which cost gives the spell the target is said where the effect asks for it.
        let spec = TargetSpec {
            if_paid: None,
            unless_paid: None,
            ..spec
        };
        if spec == TargetSpec::any_target() {
            return Some("any target".to_owned());
        }
        if spec == TargetSpec::any_target_of_opponents_choice() {
            return Some("any target of an opponent's choice".to_owned());
        }
        if spec == TargetSpec::any_target_dealt_damage() {
            return Some("any target that was dealt damage this turn".to_owned());
        }
        // "Any target other than that permanent": Toralf, God of Fury's.
        if spec == TargetSpec::any_target().other_than_that() {
            let that = self.objects(crate::Objects::TriggeredOn);
            return Some(format!("any target other than {that}"));
        }
        // "Any other target": any target but the ability's source (Screaming Nemesis), or but
        // what an earlier target of the spell chose (Bond of Passion).
        // So is one that is not what the source is attached to ("enchanted creature deals
        // damage ... to any other target").
        if spec == TargetSpec::any_target().other()
            || spec == TargetSpec::any_target().distinct()
            || spec.kind == TargetKind::PermanentOrPlayer && spec.filter.excludes_attached_host()
        {
            return Some("any other target".to_owned());
        }
        // "Any target that isn't a Dinosaur", which every player is too.
        if let Filter::All([any, Filter::Not(but)]) = spec.filter
            && *any == TargetSpec::any_target().filter
            && spec
                == (TargetSpec {
                    filter: spec.filter,
                    ..TargetSpec::any_target()
                })
        {
            let but = self
                .noun(**but, Kind::Permanent)
                .indefinite(Kind::Permanent);
            return Some(format!("any target that isn't {but}"));
        }
        // "Any target" without battles (see CR 115.4).
        let creature_or_planeswalker = crate::Types::CREATURE.union(crate::Types::PLANESWALKER);
        if spec
            == TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(creature_or_planeswalker),
            )
        {
            return Some("target creature, planeswalker, or player".to_owned());
        }
        // "Target opponent, creature an opponent controls, or planeswalker an opponent controls".
        if spec.kind == TargetKind::PermanentOrOpponent
            && spec.count == 1
            && !spec.optional
            && let Some(text) = opponent_or_theirs(spec.filter)
        {
            return Some(text);
        }
        // "Up to two other targets": any targets, so no noun for the filter, which would
        // leave out players (CR 115.4).
        if spec.count > 1 && spec == TargetSpec::any_target().distinct().range(0, spec.count) {
            return Some(format!("up to {} other targets", number(spec.count)));
        }
        // "Each of up to three targets": several of any target.
        if spec.several()
            && spec.per == PerPlayer::No
            && (TargetSpec {
                count: 1,
                optional: false,
                minimum: TargetSpec::any_target().minimum,
                ..spec
            }) == TargetSpec::any_target()
        {
            return Some(format!("{}targets", how_many(spec)));
        }
        if let Some(said) = self.player_or_permanents(spec) {
            return Some(said);
        }
        if let Some(said) = super::adventure::target_in_exile(spec) {
            return Some(said);
        }
        if let Some(listed) = spells_or_triggered_ability(spec) {
            return Some(format!("target {listed}"));
        }
        self.abilities_or_spell(spec)
    }

    /// "Target player, planeswalker, or Sliver creature": a player, a planeswalker or a
    /// permanent of another kind, the player first. A subtype stands before its card type.
    fn player_or_permanents(&mut self, spec: TargetSpec) -> Option<String> {
        let Filter::AnyOf(branches) = spec.filter else {
            return None;
        };
        if spec != TargetSpec::one(TargetKind::PermanentOrPlayer, spec.filter)
            || !branches.contains(&Filter::Types(Types::PLANESWALKER))
        {
            return None;
        }
        let kind = Kind::Permanent;
        let mut named = vec!["player".to_owned()];
        for &branch in branches {
            let noun = match branch {
                Filter::All(&[subtype @ Filter::SubtypeWord(_), types @ Filter::Types(_)]) => {
                    let mut noun = self.noun(types, kind);
                    self.add(&mut noun, subtype, kind);
                    noun
                }
                other => self.noun(other, kind),
            };
            named.push(noun.singular(kind));
        }
        Some(format!("target {}", list(&named, "or")))
    }

    /// "Target activated ability, triggered ability, or noncreature spell": a filter that
    /// says which spells follows the abilities.
    fn abilities_or_spell(&mut self, spec: TargetSpec) -> Option<String> {
        if spec.kind != TargetKind::SpellOrAbility
            || matches!(spec.filter, Filter::Any | Filter::Whose(_))
            || spec.several()
        {
            return None;
        }
        let spell = self.noun(spec.filter, Kind::Spell).singular(Kind::Spell);
        Some(format!(
            "target activated ability, triggered ability, or {spell}"
        ))
    }

    /// "Instant or sorcery card from your graveyard or exiled card with flashback you own": a
    /// filter of two branches, each naming its zone ([`Filter::InZone`]).
    fn graveyard_or_exiled(&mut self, spec: TargetSpec) -> String {
        let (graveyard, exiled) =
            zone_branches(spec.filter).expect("a graveyard-or-exile target names both zones");
        let kind = Kind::Card(None);
        let graveyard = self.noun(graveyard, kind).singular(kind);
        let exiled = self.noun(exiled, kind).singular(kind);
        format!("target {graveyard} from your graveyard or exiled {exiled} you own")
    }

    /// "Up to X other target creatures from the battlefield and/or creature cards from
    /// graveyards", or of one target "another target creature or creature card from a graveyard".
    fn permanent_or_graveyard(&mut self, spec: TargetSpec) -> String {
        let card = Kind::Card(None);
        let permanent = self.noun(spec.filter, Kind::Permanent);
        let buried = self.noun(spec.filter, card);
        let count = how_many(spec);
        if spec.several() {
            let other = if spec.other { "other " } else { "" };
            return format!(
                "{count}{other}target {} from the battlefield and/or {} from graveyards",
                permanent.plural(Kind::Permanent),
                buried.plural(card)
            );
        }
        let other = match (spec.other, spec.optional) {
            (true, false) => "another ",
            (true, true) => "other ",
            (false, _) => "",
        };
        format!(
            "{count}{other}target {} or {} from a graveyard",
            permanent.singular(Kind::Permanent),
            buried.singular(card)
        )
    }

    /// "Target nonland permanent or suspended card".
    fn permanent_or_exiled(&mut self, spec: TargetSpec) -> String {
        let (permanents, cards) =
            on_battlefield_or_exiled(spec.filter).expect("the filter says what each zone's are");
        let card = Kind::Card(None);
        let permanent = self.noun(permanents, Kind::Permanent);
        let exiled = self.noun(cards, card);
        format!(
            "{}target {} or {}",
            how_many(spec),
            permanent.singular(Kind::Permanent),
            exiled.singular(card)
        )
    }

    /// "Target spell, nonland permanent, or card in a graveyard": one filter for all three,
    /// which lets every card in a graveyard be chosen.
    fn any_of_three_zones(&mut self, spec: TargetSpec) -> String {
        let permanents = match spec.filter {
            Filter::AnyOf([Filter::InZone(Zone::Graveyard), permanents]) => *permanents,
            filter => filter,
        };
        let permanent = self
            .noun(permanents, Kind::Permanent)
            .singular(Kind::Permanent);
        format!("target spell, {permanent}, or card in a graveyard")
    }

    /// What the targets of `spec` must be to each other, after what each must be: "that share a
    /// creature type", "controlled by the same opponent", "with total mana value X or less".
    pub(super) fn together(&mut self, noun: &mut Noun, spec: TargetSpec) {
        // An instant or sorcery has no source that chose a type as it entered: its caster chooses.
        if spec.filter.chosen_kind() == Some(ChosenKind::CreatureType)
            && (self.face).is_some_and(|face| face.types.intersects(INSTANT_OR_SORCERY))
            && let Some(chosen) =
                (noun.suffixes.iter_mut()).find(|suffix| suffix.text(false) == "of the chosen type")
        {
            *chosen = Suffix::Fixed("of the creature type of your choice".to_owned());
        }
        if let Some(quality) = spec.sharing {
            if quality == Quality::Controller {
                if let Some(pos) = noun
                    .suffixes
                    .iter()
                    .position(|s| s.text(false) == "an opponent controls")
                {
                    noun.suffixes[pos] =
                        Suffix::Fixed("controlled by the same opponent".to_owned());
                } else {
                    noun.suffix("controlled by the same player".to_owned());
                }
            } else {
                noun.suffix(format!("that share a {}", quality.singular()));
            }
        }
        if spec.no_shared_type {
            noun.suffix("that share no creature types".to_owned());
        }
        if let Some(stat) = spec.same_value {
            noun.suffix(format!("with equal {}", stat.name()));
        }
        if let Some((stat, amount)) = spec.total {
            // The number a reflexive ability carries is the X its player just paid.
            let amount = if matches!(amount, Amount::Carried) {
                "X".to_owned()
            } else {
                self.amount(*amount)
            };
            noun.suffix(format!("with total {} {amount} or less", stat.name()));
        }
    }

    /// A target that names spells and permanents separately keeps their printed order
    /// in both the rules text and the prompt.
    fn spell_or_permanent(&mut self, spec: TargetSpec, several: bool) -> Option<String> {
        if spec.kind != TargetKind::SpellOrPermanent {
            return None;
        }
        if let Filter::AnyOf(branches) = spec.filter
            && branches.iter().any(|&branch| in_stack(branch))
        {
            let each: Vec<String> = branches
                .iter()
                .map(|&branch| {
                    let branch_kind = if in_stack(branch) {
                        Kind::Spell
                    } else {
                        Kind::Permanent
                    };
                    let one = self.noun(branch, branch_kind);
                    if several {
                        one.plural(branch_kind)
                    } else {
                        one.singular(branch_kind)
                    }
                })
                .collect();
            Some(list(&each, "or"))
        } else if let Filter::ColorWords(set) = spec.filter {
            let color = list(&colors(set.read(&self.words)), "or");
            let objects = if several {
                "spells or permanents that are"
            } else {
                "spell or permanent that's"
            };
            Some(format!("{objects} {color}"))
        } else {
            None
        }
    }

    /// What the word "target" may choose, without the word: "creature or Vehicle", as an
    /// Aura's "Enchant creature or Vehicle" says it
    /// ([CR 702.5a](https://yawgatog.com/resources/magic-rules/#R7025a)).
    pub(in crate::render) fn target_noun(&mut self, spec: TargetSpec) -> String {
        let kind = match spec.kind {
            TargetKind::Spell
            | TargetKind::SpellOrTriggeredAbility
            | TargetKind::SpellOrAbility => Kind::Spell,
            TargetKind::GraveyardCard => Kind::Card(Some(Zone::Graveyard)),
            TargetKind::GraveyardOrExiledCard | TargetKind::ExiledCard => {
                Kind::Card(Some(Zone::Exile))
            }
            TargetKind::AnteCard => Kind::Card(Some(Zone::Ante)),
            TargetKind::Player => Kind::Player,
            TargetKind::Ability
            | TargetKind::ActivatedAbility
            | TargetKind::LoyaltyAbility
            | TargetKind::TriggeredAbility => {
                Kind::Ability(spec.kind.abilities().expect("an ability"))
            }
            TargetKind::SpellOrPermanent => {
                return self.spell_or_permanent(spec, false).unwrap_or_else(|| {
                    let noun = self.noun(spec.filter, Kind::Permanent);
                    format!("spell or {}", noun.singular(Kind::Permanent))
                });
            }
            TargetKind::Permanent
            | TargetKind::PermanentOrPlayer
            | TargetKind::PermanentOrGraveyardCard
            | TargetKind::PermanentOrExiledCard
            | TargetKind::SpellPermanentOrGraveyardCard
            | TargetKind::PermanentOrOpponent
            | TargetKind::DamagedPermanentOrPlayer => Kind::Permanent,
        };
        let noun = self.noun(spec.filter, kind);
        noun.singular(kind)
    }
}

/// What a graveyard-or-exile target asks of the card in each zone: the two filters of
/// `Filter::All(&[Filter::Owned(you), Filter::AnyOf(&[graveyard, exiled])])`, where each branch
/// is `Filter::All(&[Filter::InZone(zone), what])`.
fn zone_branches(filter: Filter) -> Option<(Filter, Filter)> {
    let Filter::All(
        [
            Filter::Owned(crate::effect::Players::You),
            Filter::AnyOf([graveyard, exiled]),
        ],
    ) = filter
    else {
        return None;
    };
    let within = |branch: &Filter, zone: Zone| {
        if let Filter::All([Filter::InZone(named), what]) = *branch
            && *named == zone
        {
            Some(*what)
        } else {
            None
        }
    };
    Some((
        within(graveyard, Zone::Graveyard)?,
        within(exiled, Zone::Exile)?,
    ))
}

/// What a filter read of permanents and of cards in exile asks of each: the two filters of
/// `Filter::AnyOf(&[permanents, exiled])`, where the first is `Filter::InZone(Zone::Battlefield)`,
/// alone or before what it asks of the permanents.
pub(in crate::render) fn on_battlefield_or_exiled(filter: Filter) -> Option<(Filter, Filter)> {
    let Filter::AnyOf(&[permanents, exiled]) = filter else {
        return None;
    };
    let permanents = match permanents {
        Filter::InZone(Zone::Battlefield) => Filter::Any,
        Filter::All(&[Filter::InZone(Zone::Battlefield), what]) => what,
        _ => return None,
    };
    Some((permanents, exiled))
}

/// "Instant spell, sorcery spell, or triggered ability": what one target of a spell of several
/// card types or a triggered ability may be. A filter that names one kind of spell follows the
/// ability instead, "triggered ability or colorless spell".
fn spells_or_triggered_ability(spec: TargetSpec) -> Option<String> {
    let Filter::Types(types) = spec.filter else {
        return None;
    };
    let mut kinds = crate::render::words::types(types);
    if spec != TargetSpec::one(TargetKind::SpellOrTriggeredAbility, spec.filter) || kinds.len() < 2
    {
        return None;
    }
    for kind in &mut kinds {
        kind.push_str(" spell");
    }
    kinds.push("triggered ability".to_owned());
    Some(list(&kinds, "or"))
}

impl Noun {
    /// Places a suffix before the words that say which zone, so that "with different names"
    /// sits between "creature cards" and "from your graveyard".
    fn before_zone(&mut self, text: String) {
        let at = self
            .suffixes
            .iter()
            .position(|s| {
                ["from ", "in "]
                    .iter()
                    .any(|zone| s.text(false).starts_with(zone))
            })
            .unwrap_or(self.suffixes.len());
        self.suffixes.insert(at, Suffix::Fixed(text));
    }

    /// "With different mana values", or where the cards are also bounded, "that each have a
    /// different mana value X or less".
    fn different_mana_values(&mut self) {
        let bounded = self.suffixes.iter_mut().find_map(|suffix| {
            let text = suffix.text(false);
            let bound = text.strip_prefix("with mana value ")?.to_owned();
            Some((suffix, bound))
        });
        match bounded {
            Some((suffix, bound)) => {
                *suffix = Suffix::Fixed(format!("that each have a different mana value {bound}"));
            }
            None => self.before_zone("with different mana values".to_owned()),
        }
    }
}

/// "Enters, for each isolation counter on it": what a permanent does whose ability has a target for
/// each of its counters ([`TriggerEvent::EntersCounting`]).
pub(in crate::render) fn enters_counting(kind: CounterKind) -> String {
    format!("enters, for each {} counter on it", kind.name())
}

/// "Creature cards with different names from your graveyard" ([`TargetSpec::different`]).
fn different(noun: &mut Noun, spec: TargetSpec) {
    match spec.different {
        Some(Quality::Name) => noun.before_zone("with different names".to_owned()),
        Some(Quality::Power) => noun.before_zone("with different powers".to_owned()),
        Some(Quality::ManaValue) => noun.different_mana_values(),
        Some(Quality::Controller) => {
            noun.before_zone("controlled by different players".to_owned());
        }
        Some(Quality::CardType) => noun.before_zone("of each card type".to_owned()),
        Some(
            Quality::PermanentType
            | Quality::CreatureType
            | Quality::BasicLandType
            | Quality::Color
            | Quality::CounterKind
            | Quality::ColorPair
            | Quality::ManaCost
            | Quality::PlaneswalkerType,
        )
        | None => {}
    }
}

/// How many targets an instance of the word "target" says, with the space after it, such as
/// "up to two " or "X ". One target says nothing.
fn how_many(spec: TargetSpec) -> String {
    match (spec.optional, spec.count) {
        _ if spec.is_one_of_each_card_type() => "up to one ".to_owned(),
        (true, _) if spec.up_to_x && spec.x_times == 2 => "up to twice X ".to_owned(),
        (true, _) if spec.up_to_x || spec.up_to_amount.is_some() => "up to X ".to_owned(),
        (true, _) if spec.up_to_carried => "up to that many ".to_owned(),
        // "Any number of target artifacts": none to as many as there are.
        (true, u8::MAX) if spec.minimum == 0 => "any number of ".to_owned(),
        // A game seats at most six players, so up to six of them is any number.
        (true, 6..) if spec.minimum == 0 && spec.kind == TargetKind::Player => {
            "any number of ".to_owned()
        }
        // "One or two target creatures": at least one must be chosen.
        (true, n) if spec.minimum > 0 => {
            let counts: Vec<String> = (spec.minimum..=n)
                .map(crate::render::words::number)
                .collect();
            format!("{} ", list(&counts, "or"))
        }
        (true, n) => format!("up to {} ", crate::render::words::number(n)),
        (false, _) if spec.exactly_x => "X ".to_owned(),
        (false, 1) => String::new(),
        (false, n) => format!("{} ", crate::render::words::number(n)),
    }
}

/// "Target opponent, creature an opponent controls, or planeswalker an opponent controls": an
/// opponent or a permanent of one of two or more types that an opponent controls.
fn opponent_or_theirs(filter: Filter) -> Option<String> {
    let Filter::All(&[Filter::Types(types), Filter::Whose(&Players::EachOpponent)]) = filter else {
        return None;
    };
    let mut choices = vec!["opponent".to_owned()];
    let kinds = type_names(types).into_iter();
    choices.extend(kinds.map(|kind| format!("{kind} an opponent controls")));
    (choices.len() > 2).then(|| format!("target {}", list(&choices, "or")))
}

/// Who "target player or planeswalker" and "target opponent or planeswalker" name before the
/// permanent: a player, or a planeswalker that may be anyone's.
fn before_planeswalker(spec: TargetSpec) -> &'static str {
    if spec.filter != Filter::Types(crate::Types::PLANESWALKER) {
        return "";
    }
    match spec.kind {
        TargetKind::PermanentOrPlayer => "player or ",
        TargetKind::PermanentOrOpponent => "opponent or ",
        _ => "",
    }
}

/// Whether `filter` says whose the permanents are, and says `who`.
fn is_whose(filter: Filter, who: &'static Players) -> bool {
    let whose = Filter::Whose(who);
    filter == whose || matches!(filter, Filter::All(parts) if parts.contains(&whose))
}

/// What `kind` names after the noun of its filter: "or ability" of "target spell or ability",
/// whose filter names the spells, and "or opponent" of "another target permanent or opponent",
/// whose filter names the permanents. So does "or player" of "target creature or player", which
/// no planeswalker is (see CR 115.4 for "any target").
fn beside_the_filter(spec: TargetSpec, several: bool) -> &'static str {
    let or_player =
        spec.filter == Filter::Types(crate::Types::CREATURE) || spec.filter == Filter::Any;
    match (spec.kind, several) {
        (TargetKind::PermanentOrPlayer, false) if or_player => " or player",
        (TargetKind::PermanentOrPlayer, true) if or_player => " or players",
        (TargetKind::SpellOrAbility, false) => " or ability",
        (TargetKind::SpellOrAbility, true) => " and/or abilities",
        (TargetKind::PermanentOrOpponent, false) => " or opponent",
        (TargetKind::PermanentOrOpponent, true) => " or opponents",
        _ => "",
    }
}
