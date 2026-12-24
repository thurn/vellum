//! Wordings that say several parts of one continuous effect together: "is a Spider Hero in
//! addition to its other types", "becomes an artifact creature with base power and toughness
//! 3/3" and "is a Citizen with base power and toughness 1/1".

use super::Ctx;
use super::words::{keywords, list, plural, supertypes, with_article};
use crate::ability::Ability;
use crate::characteristics::{Subtype, Types};
use crate::continuous::{Duration, LayerSpec, Modification};
use crate::effect::{Amount, Effect, Objects};
use crate::filter::Filter;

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
        let (mut adjectives, rest) =
            if let [Modification::AddSupertypes(set), rest @ ..] = modifications {
                (supertypes(*set), rest)
            } else {
                (Vec::new(), modifications)
            };
        let supertyped = usize::from(!adjectives.is_empty());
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
        let said = supertyped + subtypes.len();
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
            format!("{verb} {types} in addition to {their} other types"),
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
        self.below_devotion(layer)
            .or_else(|| self.typed_with_base_pt(layer))
            .or_else(|| self.attached_becomes(layer))
            .or_else(|| self.types_and_ability(layer))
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

    /// A static ability and a rule change of the same paragraph about the same objects, which
    /// Oracle text says as one sentence: "Spiders you control get +1/+1 and can't be blocked by
    /// creatures with defender."
    pub(super) fn layer_and_rule(&mut self, before: &Ability, ability: &Ability) -> Option<String> {
        let (layer, _) = before.layer().zip(ability.rule())?;
        if layer.condition.is_some() || ability.condition().is_some() {
            return None;
        }
        let who = super::words::capitalized(&self.modified_objects(layer.affected));
        let first = self.paragraph(before);
        let second = self.paragraph(ability);
        let rest = second
            .strip_prefix(&who)
            .filter(|rest| rest.starts_with(' '))?;
        Some(format!("{} and{rest}", first.strip_suffix('.')?))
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
