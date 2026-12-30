//! Wordings that say several parts of one continuous effect together: "is a Spider Hero in
//! addition to its other types", "becomes an artifact creature with base power and toughness
//! 3/3" and "is a Citizen with base power and toughness 1/1".

use super::Ctx;
use super::filters::Kind;
use super::words::{colors, how_many, keywords, list, plural, supertypes, with_article};
use crate::ability::Ability;
use crate::characteristics::{Subtype, Types};
use crate::continuous::{Duration, LayerSpec, Modification};
use crate::effect::build::permanents;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// The creature types that `modifications` starts by adding, after a supertype if it adds
    /// one first, as one phrase after `verb`: "is a Spider Hero in addition to its other types",
    /// "becomes a legendary Spider Hero in addition to its other types". Also returns how many
    /// modifications the phrase says. `None` for fewer than two, which have their own wording.
    pub(super) fn added_types(
        &self,
        modifications: &[Modification],
        verb: &str,
        several: bool,
    ) -> Option<(String, usize)> {
        // "Is a white Angel in addition to its other colors and types": a color added with the
        // creature type is said with it.
        let (mut adjectives, rest, colored) = match modifications {
            [Modification::AddColorWords(set), rest @ ..] => {
                let colors = list(&colors(set.read(&self.words)), "and");
                (vec![colors], rest, true)
            }
            [Modification::AddSupertypes(set), rest @ ..] => (supertypes(*set), rest, false),
            _ => (Vec::new(), modifications, false),
        };
        let prefixed = usize::from(!adjectives.is_empty());
        let subtypes: Vec<Subtype> = rest
            .iter()
            .map_while(|modification| {
                if let Modification::AddSubtypeWord(word) = modification {
                    Some(word.read(&self.words))
                } else {
                    None
                }
            })
            .take_while(|subtype| subtype.card_type().contains(Types::CREATURE))
            .collect();
        let said = prefixed + subtypes.len();
        let (last, before) = subtypes.split_last()?;
        if said < 2 {
            return None;
        }
        adjectives.extend(before.iter().map(|subtype| subtype.name().to_owned()));
        let (noun, their) = if several {
            (plural(last.name()), "their")
        } else {
            (last.name().to_owned(), "its")
        };
        adjectives.push(noun);
        let types = adjectives.join(" ");
        let types = if several { types } else { with_article(&types) };
        Some((
            format!(
                "{verb} {types} in addition to {their} other {}types",
                if colored { "colors and " } else { "" }
            ),
            said,
        ))
    }

    /// [`Ctx::added_types`] of a resolving effect on `objects`. A Vehicle or another
    /// noncreature artifact that gains the creature type "becomes an artifact creature", with
    /// no "in addition to its other types", which those words already say
    /// ([CR 205.1b](https://yawgatog.com/resources/magic-rules/#R2051b)): "these effects also
    /// allow the object to retain all of its prior card types and subtypes."
    pub(super) fn becomes_types(
        &self,
        objects: Objects,
        modifications: &[Modification],
        several: bool,
    ) -> Option<(String, usize)> {
        let vehicle = self.face.is_some_and(|face| {
            face.types.contains(Types::ARTIFACT) && !face.types.contains(Types::CREATURE)
        });
        if vehicle
            && objects == Objects::This
            && matches!(modifications, [Modification::AddTypes(set)]
                if *set == Types::ARTIFACT.union(Types::CREATURE))
        {
            return Some(("becomes an artifact creature".to_owned(), 1));
        }
        let verb = if several { "become" } else { "becomes" };
        self.added_types(modifications, verb, several)
    }

    /// "Becomes an artifact creature with base power and toughness 3/3". Oracle text leaves out
    /// "in addition to its other types" here, because the words "artifact creature" already keep
    /// them ([CR 205.1b](https://yawgatog.com/resources/magic-rules/#R2051b)): "Some effects
    /// state that an object becomes an 'artifact creature'; these effects also allow the object
    /// to retain all of its prior card types and subtypes."
    /// [`Ctx::becomes_artifact_creature_with`] of what an effect changes. A target that is no
    /// creature is said in the short form, "becomes a 4/4 artifact creature": Oracle text says
    /// "with base power and toughness" of what may have been a creature already.
    pub(super) fn becomes_artifact_creature_of(
        &mut self,
        objects: Objects,
        (power, toughness): (Amount, Amount),
        several: bool,
    ) -> String {
        if let (Amount::Fixed(p), Amount::Fixed(t)) = (power, toughness) {
            let noncreature = match objects {
                Objects::Target(spec) => self
                    .targets
                    .get(spec.index())
                    .is_some_and(|&spec| self.target_phrase(spec).contains("target noncreature ")),
                Objects::This if !several => self.face.is_some_and(|face| {
                    face.types.contains(Types::ARTIFACT) && !face.types.contains(Types::CREATURE)
                }),
                Objects::All {
                    filter: Filter::All(parts),
                    ..
                } => parts.contains(&Filter::Not(&Filter::Types(Types::CREATURE))),
                _ => false,
            };
            if noncreature {
                return if several {
                    format!("become {p}/{t} artifact creatures")
                } else {
                    format!("becomes a {p}/{t} artifact creature")
                };
            }
        }
        self.becomes_artifact_creature_with((power, toughness), several)
    }

    pub(super) fn becomes_artifact_creature_with(
        &mut self,
        (power, toughness): (Amount, Amount),
        several: bool,
    ) -> String {
        let becomes = if several {
            "become artifact creatures"
        } else {
            "becomes an artifact creature"
        };
        format!("{becomes} with {}", self.base_pt(power, toughness))
    }

    /// A static ability whose text is said as a whole rather than one part after another.
    pub(super) fn whole_layer(&mut self, layer: &LayerSpec) -> Option<String> {
        self.lands_still(layer)
            .or_else(|| self.attached_land_still(layer))
            .or_else(|| self.below_devotion(layer))
            .or_else(|| self.typed_with_base_pt(layer))
            .or_else(|| self.attached_becomes(layer))
            .or_else(|| self.types_and_ability(layer))
            .or_else(|| self.keywords_and_protection_borrowed(layer))
            .or_else(|| self.borrowed_from_opponents(layer))
            .or_else(|| self.keywords_delved(layer))
            .or_else(|| self.keywords_removed_from_draft(layer))
            .or_else(|| self.this_and_those_controlled(layer))
            .or_else(|| self.lent_by_library_top(layer))
            .or_else(|| self.while_each_controls_few(layer))
    }

    /// "Three or fewer lands": as many as a [`Filter::ControllerHasAtMost`] lets a player control.
    pub(super) fn few_controlled(&mut self, most: u8, counted: Filter) -> String {
        let noun = self.noun(counted, Kind::Permanent).plural(Kind::Permanent);
        format!("{} {noun}", how_many(Comparison::AtMost, most))
    }

    /// "As long as you control one or more [permanents], this creature and those creatures get
    /// +1/+1", as Noble Banneret says: a change to the object itself and to what its own condition
    /// counts.
    fn this_and_those_controlled(&mut self, layer: &LayerSpec) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::AnyOf(&[Filter::OneOf(Objects::This), those]),
        } = layer.affected
        else {
            return None;
        };
        let counted = permanents(those);
        let Some(Condition::Compare(
            Amount::Count(&objects),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )) = layer.condition
        else {
            return None;
        };
        if objects != counted {
            return None;
        }
        let kinds = (self.noun_without_you(those, Kind::Permanent)?).plural(Kind::Permanent);
        let everyone = LayerSpec {
            affected: permanents(Filter::Any),
            condition: None,
            ..*layer
        };
        let changed = self.layered(&everyone);
        let changed = changed.split_once("permanents ")?.1;
        let this = &self.this;
        Some(format!(
            "as long as you control one or more {kinds}, {this} and those creatures {changed}"
        ))
    }

    /// "Basic lands each player controls have shroud as long as that player controls three or fewer
    /// lands": a change to the permanents of each player who controls few enough of some kind
    /// ([`Filter::ControllerHasAtMost`]).
    fn while_each_controls_few(&mut self, layer: &LayerSpec) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All([rest @ .., Filter::ControllerHasAtMost(most, counted)]),
        } = layer.affected
        else {
            return None;
        };
        if layer.condition.is_some() {
            return None;
        }
        let who = (self.noun(Filter::All(rest), Kind::Permanent)).plural(Kind::Permanent);
        let everyone = LayerSpec {
            affected: crate::effect::build::permanents(Filter::Any),
            ..*layer
        };
        let changed = self.layered(&everyone);
        let changed = changed.split_once("permanents ")?.1;
        let few = self.few_controlled(*most, **counted);
        Some(format!(
            "{who} each player controls {changed} as long as that player controls {few}"
        ))
    }

    /// "All Forests are 1/1 creatures that are still lands": lands that a static ability
    /// makes creatures ([CR 205.1b](https://yawgatog.com/resources/magic-rules/#R2051b):
    /// "all the object's prior card types, supertypes, and subtypes are retained").
    fn lands_still(&mut self, layer: &LayerSpec) -> Option<String> {
        let [
            Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)),
            Modification::AddTypes(Types::CREATURE),
            ref rest @ ..,
        ] = *layer.modifications
        else {
            return None;
        };
        let gained = match *rest {
            [] => None,
            [Modification::AddKeywords(set)] => Some(set),
            _ => return None,
        };
        let Objects::All { filter, .. } = layer.affected else {
            return None;
        };
        let lands = filter.conjunction().map_or_else(
            || self.is_land_filter(filter),
            |parts| parts.iter().any(|&part| self.is_land_filter(part)),
        );
        if !lands || layer.condition.is_some() {
            return None;
        }
        let who = self.modified_objects(layer.affected);
        let who = who.strip_prefix("each ").map_or(who.clone(), str::to_owned);
        self.plural = self.is_plural(layer.affected);
        // "Lands you control are 2/2 creatures with first strike. They're still lands."
        self.plural.then(|| match gained {
            None => format!("{who} are {power}/{toughness} creatures that are still lands"),
            Some(set) => format!(
                "{who} are {power}/{toughness} creatures with {}. They're still lands",
                list(&keywords(set), "and")
            ),
        })
    }

    fn is_land_filter(&self, filter: Filter) -> bool {
        matches!(filter, Filter::Types(Types::LAND))
            || matches!(filter, Filter::SubtypeWord(word)
                if word.read(&self.words).card_type() == Types::LAND)
    }

    /// "As long as enchanted artifact isn't a creature, it's an artifact creature with power
    /// and toughness each equal to its mana value": "artifact creature" keeps the other types
    /// ([CR 205.1b](https://yawgatog.com/resources/magic-rules/#R2051b): "these effects also
    /// allow the object to retain all of its prior card types and subtypes"). The caller says
    /// the condition.
    pub(super) fn attached_animated(&mut self, layer: &LayerSpec) -> Option<String> {
        let (Objects::AttachedTo, Some(_)) = (layer.affected, layer.condition) else {
            return None;
        };
        let [Modification::AddTypes(_), Modification::SetBasePt(_, _)] = layer.modifications else {
            return None;
        };
        let (power, toughness) = artifact_creature_base(layer.modifications)?;
        let stats = self.base_pt(power, toughness).replacen(
            "base power and base toughness",
            "power and toughness",
            1,
        );
        Some(format!("it's an artifact creature with {stats}"))
    }

    /// "It's a 0/0 creature in addition to its other types and it has annihilator 2": a
    /// permanent that becomes a creature is said with its power and toughness in front.
    pub(super) fn creature_with_base_pt(&mut self, layer: &LayerSpec) -> Option<String> {
        let [
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)),
            Modification::Grant(_),
        ] = layer.modifications
        else {
            return None;
        };
        if layer.affected != Objects::This {
            return None;
        }
        let text = self.layered(layer);
        let based = format!(", has base power and toughness {power}/{toughness}, and ");
        let (types, rest) = text.split_once(&based)?;
        let types = types.replacen(
            " creature in addition",
            &format!(" {power}/{toughness} creature in addition"),
            1,
        );
        Some(format!("{types} and it {rest}"))
    }

    /// A static ability that sets a creature type and the base power and toughness of one
    /// object, as Spider-Man No More says it: "Enchanted creature is a Citizen with base power
    /// and toughness 1/1. It has defender and loses all other abilities." Losing all abilities
    /// before gaining keywords leaves the object those keywords, hence "other".
    fn typed_with_base_pt(&mut self, layer: &LayerSpec) -> Option<String> {
        let [
            Modification::SetSubtypeWord(word),
            Modification::SetBasePt(power, toughness),
            rest @ ..,
        ] = layer.modifications
        else {
            return None;
        };
        if layer.condition.is_some() || self.is_plural(layer.affected) {
            return None;
        }
        let abilities = match rest {
            [] => String::new(),
            [
                Modification::LoseAllAbilities,
                Modification::AddKeywords(gained),
            ] => {
                format!(
                    ". It has {} and loses all other abilities",
                    list(&keywords(*gained), "and")
                )
            }
            _ => return None,
        };
        let who = self.modified_objects(layer.affected);
        let subtype = with_article(word.read(&self.words).name());
        let base = self.base_pt(**power, **toughness);
        Some(format!("{who} is {subtype} with {base}{abilities}"))
    }

    /// An instruction after `previous`: "Untap Hydro-Man. Until your next turn, he becomes a
    /// land" calls the object the ability is on "it" when `previous` untapped it.
    pub(super) fn effect_after(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
    ) -> Vec<String> {
        // "It's still a land": the land that just became a creature keeps its own type
        // (CR 205.1b: "all the object's prior card types, supertypes, and subtypes are
        // retained").
        if let (
            Some(Effect::Modify {
                objects: animated,
                modifications,
                duration: lasting,
            }),
            Effect::Modify {
                objects,
                modifications: [Modification::AddTypes(kept)],
                duration,
            },
        ) = (previous, effect)
            && animated == objects
            && lasting == duration
            && *kept == Types::LAND
            && modifications
                .iter()
                .any(|m| matches!(m, Modification::AddTypes(set) if set.contains(Types::CREATURE)))
        {
            return vec!["it's still a land".to_owned()];
        }
        // "Birds and Frogs you control get +1/+1 until end of turn. Untap them."
        if let (Some(Effect::Modify { objects, .. }), Effect::Untap(untapped)) = (previous, effect)
            && objects == untapped
            && names_creature_types(*untapped)
        {
            return vec!["untap them".to_owned()];
        }
        if matches!(
            (previous, effect),
            (
                Some(Effect::Untap(Objects::This)),
                Effect::Modify {
                    objects: Objects::This,
                    ..
                },
            ) | (
                // "This creature gets +1/+1 until end of turn. Untap it."
                Some(Effect::Modify {
                    objects: Objects::This,
                    ..
                }),
                Effect::Untap(Objects::This),
            ) | (
                // "Put a +1/+1 counter on this creature. It deals 2 damage to each opponent."
                Some(Effect::AddCounters {
                    objects: Objects::This,
                    ..
                }),
                Effect::DealDamage { .. },
            )
        ) {
            self.effect_on_it(effect)
        } else {
            self.effect(effect)
        }
    }

    /// One effect whose text calls the object the ability is on "it", because the words just
    /// before named that object.
    pub(super) fn effect_on_it(&mut self, effect: &Effect) -> Vec<String> {
        let saved = std::mem::replace(&mut self.this_is_it, true);
        let clauses = self.effect(effect);
        self.this_is_it = saved;
        clauses
    }

    /// Two static abilities of the same paragraph that change the same objects in different layers,
    /// which Oracle text says as one sentence: "Creatures you control get +2/+2 and have vigilance,
    /// trample, and indestructible."
    pub(super) fn two_layers(&mut self, before: &Ability, ability: &Ability) -> Option<String> {
        let (first, second) = before.layer().zip(ability.layer())?;
        if first.condition.is_some()
            || second.condition.is_some()
            || first.affected != second.affected
        {
            return None;
        }
        self.joined(before, ability, first.affected)
    }

    /// A static ability that changes the power and toughness of its own permanent once more, after
    /// one of the same paragraph that does so: "Elenda gets an additional +5/+5 as long as your
    /// life total is at least 10 greater than your starting life total."
    pub(super) fn additional_pt(&mut self, before: &Ability, ability: &Ability) -> Option<String> {
        let (first, second) = before.layer().zip(ability.layer())?;
        let condition = second.condition?;
        let changes_this = first.affected == Objects::This
            && (first.modifications)
                .iter()
                .any(|m| matches!(m, Modification::ModifyPt(..)));
        if !changes_this
            || second.affected != Objects::This
            || !matches!(second.modifications, [Modification::ModifyPt(..)])
        {
            return None;
        }
        let first = self.paragraph(before);
        self.begin(&[], None);
        let text = self
            .layered(second)
            .replacen(" gets ", " gets an additional ", 1);
        let condition = self.lasting_condition(condition);
        let second = super::words::sentence(&format!("{text} as long as {condition}"));
        Some(format!("{first} {second}"))
    }

    /// A static ability and a rule change of the same paragraph about the same objects, which
    /// Oracle text says as one sentence: "Spiders you control get +1/+1 and can't be blocked by
    /// creatures with defender."
    pub(super) fn layer_and_rule(&mut self, before: &Ability, ability: &Ability) -> Option<String> {
        let (layer, _) = before.layer().zip(ability.rule())?;
        if layer.condition.is_some() || ability.condition().is_some() {
            return None;
        }
        self.joined(before, ability, layer.affected)
    }

    /// A rule change and a static ability of the same paragraph about the same objects:
    /// "Equipped creature can't be blocked and has shroud."
    pub(super) fn rule_and_layer(&mut self, before: &Ability, ability: &Ability) -> Option<String> {
        let (_, layer) = before.rule().zip(ability.layer())?;
        if layer.condition.is_some() || before.condition().is_some() {
            return None;
        }
        self.joined(before, ability, layer.affected)
    }

    /// `second` without the subject it opens with, when `first` opens with the same one:
    /// "this creature", "enchanted creature" or "equipped creature".
    pub(super) fn without_shared_subject(&self, first: &str, second: String) -> String {
        // "Foretelling cards from your hand costs {1} less and can be done on any player's turn."
        const FORETELLING: &str = "foretelling cards from your hand";
        let this = super::words::uncapitalized(&self.this);
        let first = super::words::uncapitalized(first);
        [
            this.as_str(),
            "enchanted creature",
            "equipped creature",
            FORETELLING,
        ]
        .iter()
        .map(|who| format!("{who} "))
        .filter(|who| first.starts_with(who.as_str()))
        .find_map(|who| {
            let rest = second.strip_prefix(&who)?;
            (rest.starts_with("can't ") || rest.starts_with("can be done "))
                .then(|| rest.to_owned())
        })
        .unwrap_or(second)
    }

    /// Two abilities about `objects` as one sentence that names them once.
    fn joined(&mut self, before: &Ability, ability: &Ability, objects: Objects) -> Option<String> {
        let who = super::words::capitalized(&self.modified_objects(objects));
        let first = self.paragraph(before);
        let second = self.paragraph(ability);
        let first = first.strip_suffix('.')?;
        // "Enchanted creature gets -1/-1, and its activated abilities can't be activated."
        if let Some(rest) = second.strip_prefix(&format!("{who}'s ")) {
            return Some(format!("{first}, and its {rest}"));
        }
        let rest = second
            .strip_prefix(&who)
            .filter(|rest| rest.starts_with(' '))?;
        // A permission or requirement following two predicates completes the same list.
        if (rest.starts_with(" can block ") || rest.starts_with(" attacks "))
            && let Some((stats, keywords)) = first.split_once(" and has ")
        {
            return Some(format!("{stats}, has {keywords}, and{rest}"));
        }
        Some(format!("{first} and{rest}"))
    }
}

/// Whether `objects` are those of any of a list of creature types.
fn names_creature_types(objects: Objects) -> bool {
    let Objects::All {
        filter: Filter::All(parts),
        ..
    } = objects
    else {
        return false;
    };
    parts.iter().any(|part| {
        matches!(part, Filter::AnyOf(kinds) if kinds.iter().all(|kind| matches!(
            kind,
            Filter::SubtypeWord(word) if crate::characteristics::Subtype::ALL.iter().any(|&subtype| {
                *word == crate::words::SubtypeWord::new(subtype)
                    && subtype.card_type().contains(Types::CREATURE)
            })
        )))
    })
}

/// The base power and toughness that `modifications` give an object as they make it an artifact
/// creature, if [`Ctx::becomes_artifact_creature_with`] can say both. An effect that also sets a
/// subtype or replaces the card types has a wording of its own.
pub(super) fn artifact_creature_base(modifications: &[Modification]) -> Option<(Amount, Amount)> {
    let becomes = modifications.iter().any(
        |m| matches!(m, Modification::AddTypes(set) if *set == Types::ARTIFACT.union(Types::CREATURE)),
    );
    let replaces = modifications.iter().any(|m| {
        matches!(
            m,
            Modification::SetTypes(_) | Modification::SetSubtypeWord(_)
        )
    });
    if !becomes || replaces {
        return None;
    }
    modifications.iter().find_map(|m| {
        if let Modification::SetBasePt(power, toughness) = m {
            Some((**power, **toughness))
        } else {
            None
        }
    })
}

/// `text` after its duration where Oracle text says the duration first: "Until your next turn, it
/// becomes a land and gains "{T}: Add {U}."" After a quoted ability, the duration would read as
/// part of the quotation.
pub(super) fn leading_duration(text: &str, duration: Duration) -> Option<String> {
    (duration == Duration::UntilYourNextTurn && text.ends_with('"'))
        .then(|| format!("until your next turn, {text}"))
}

/// Whether `next` only keeps the land that `effect` turns into something else a land, which
/// the text says after it: "It's still a land"
/// ([CR 205.1b](https://yawgatog.com/resources/magic-rules/#R2051b): "all the object's prior
/// card types, supertypes, and subtypes are retained").
pub(super) fn keeps_land(effect: &Effect, next: Option<&Effect>) -> bool {
    matches!(
        (effect, next),
        (
            Effect::Modify { objects, duration, .. },
            Some(Effect::Modify {
                objects: kept,
                modifications: [Modification::AddTypes(Types::LAND)],
                duration: lasting,
            }),
        ) if objects == kept && duration == lasting
    )
}
