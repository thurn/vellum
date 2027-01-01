//! What a permanent becomes: "this land becomes a 2/2 creature with all creature types", "it
//! becomes a Human Faerie Detective".

use super::super::Ctx;
use super::super::words::{color_words, keywords, list, supertypes, types, with_article};
use crate::characteristics::Types;
use crate::continuous::Modification;
use crate::effect::{Amount, Effect, Objects};
use crate::filter::Filter;
use crate::{Subtype, TargetKind};

/// What [`Ctx::joined_creature_types`] says, and which modifications it says.
pub(in crate::render::modify) struct JoinedTypes {
    pub(in crate::render::modify) text: String,
    /// Where the creature types start among the modifications, and how many there are.
    pub(in crate::render::modify) start: usize,
    pub(in crate::render::modify) count: usize,
    /// Whether the text also says the colors that the effect sets.
    pub(in crate::render::modify) says_colors: bool,
    /// Whether the text also says a protection grant after base power and toughness.
    pub(in crate::render::modify) says_protection: bool,
}

impl Ctx {
    /// "Becomes a 3/2 Human Faerie Rogue", or of what also changes color and loses all abilities
    /// "becomes a blue Dragon Illusion with base power and toughness 4/4": the creature type
    /// that replaces the old ones
    /// ([CR 205.1a](https://yawgatog.com/resources/magic-rules/#R2051a)) and those added after
    /// it, with a set base power and toughness. `None` when no type is added.
    pub(in crate::render::modify) fn joined_creature_types(
        &mut self,
        modifications: &[Modification],
    ) -> Option<JoinedTypes> {
        let start =
            (modifications.iter()).position(|m| matches!(m, Modification::SetSubtypeWord(_)))?;
        let mut words = Vec::new();
        for (at, modification) in modifications[start..].iter().enumerate() {
            // The first replaces the creature types, and the rest are added to it.
            let word = if at == 0
                && let Modification::SetSubtypeWord(word) = modification
            {
                word
            } else if at > 0
                && let Modification::AddSubtypeWord(word) = modification
            {
                word
            } else {
                break;
            };
            let subtype = word.read(&self.words);
            if !subtype.card_type().contains(Types::CREATURE) {
                break;
            }
            words.push(subtype.name().to_owned());
        }
        let count = words.len();
        if count < 2 {
            return None;
        }
        let base = modifications.iter().find_map(|modification| {
            if let Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)) =
                modification
            {
                Some(format!("{power}/{toughness}"))
            } else {
                None
            }
        });
        let color = modifications.iter().find_map(|modification| {
            if let Modification::SetColorWords(set) = modification {
                Some(color_words(set.read(&self.words)))
            } else {
                None
            }
        });
        let says_colors = modifications.contains(&Modification::LoseAllAbilities)
            && base.is_some()
            && color.is_some();
        let with_base_pt = says_colors
            || (base.is_some()
                && !modifications
                    .iter()
                    .any(|m| matches!(m, Modification::AddTypes(_) | Modification::SetTypes(_))));
        let protection = if with_base_pt && !says_colors {
            modifications.iter().find_map(|m| {
                if let Modification::AddProtection(from) = m {
                    Some(self.protection(*from, super::super::protection::SaidBy::Resolving))
                } else {
                    None
                }
            })
        } else {
            None
        };
        let says_protection = protection.is_some();
        let text = if with_base_pt {
            if says_colors {
                words.splice(0..0, color);
            }
            let base = base.unwrap_or_default();
            match protection {
                Some(protection) => format!(
                    "becomes {} with base power and toughness {base} and {protection}",
                    with_article(&words.join(" "))
                ),
                None => format!(
                    "becomes {} with base power and toughness {base}",
                    with_article(&words.join(" "))
                ),
            }
        } else {
            words.splice(0..0, base);
            format!("becomes {}", with_article(&words.join(" ")))
        };
        Some(JoinedTypes {
            text,
            start,
            count,
            says_colors,
            says_protection,
        })
    }

    /// A permanent that becomes a creature with a fixed power and toughness, said in one
    /// sentence: "this land becomes a 2/2 creature with all creature types" (Mutavault),
    /// "this artifact becomes a 2/2 white and blue Bird artifact creature with flying"
    /// (Azorius Keyrune). The types are added to the permanent's own
    /// ([CR 205.1b](https://yawgatog.com/resources/magic-rules/#R2051b): "these effects also
    /// allow the object to retain all of its prior card types and subtypes"), and a set
    /// creature type replaces its creature types
    /// ([CR 205.1a](https://yawgatog.com/resources/magic-rules/#R2051a): "the new subtype(s)
    /// replaces any existing subtypes from the appropriate set"). "This land becomes a 4/4
    /// Elemental creature. It's still a land" keeps every subtype it had, because CR 205.1b
    /// covers effects that say "that something is 'still a [type, supertype, or subtype]'", so
    /// there the creature type is added, and a set one has no such sentence. Without a creature
    /// type, only this land or a target land is said this way: "target land you control becomes a 3/3 Elemental creature with haste that's
    /// still a land". The flag asks the caller to say that it is still a land.
    /// `None` for any other effect.
    pub(in crate::render) fn animate(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
    ) -> Option<(String, bool)> {
        // "Becomes an X/X Elemental creature": one amount for both, which "where X is" says.
        if self.where_x
            && self.still_land_follows
            && let Some(at) = modifications.iter().position(|&modification| {
                matches!(modification, Modification::SetBasePt(power, toughness)
                    if power == toughness && !matches!(power, Amount::Fixed(_)))
            })
        {
            let Modification::SetBasePt(amount, _) = modifications[at] else {
                return None;
            };
            let mut sized = modifications.to_vec();
            sized[at] = Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0));
            let (text, still_land) = self.animate(objects, &sized)?;
            if self.says_x(*amount) {
                let text = text.replacen("a 0/0", "an X/X", 1);
                return Some((text.replacen("0/0", "X/X", 1), still_land));
            }
            return None;
        }
        let said_after = self.still_land_follows;
        let is_land = said_after
            || objects == Objects::This
                && self
                    .face
                    .is_some_and(|face| face.types.contains(Types::LAND))
            || self.targets_a_land(objects)
            || objects == Objects::Those && self.chooses_a_cave();
        let mut granted = None;
        let mut creature = None;
        let mut base = None;
        let mut colors = None;
        let mut subtypes = Vec::new();
        let mut replaces = false;
        let mut sets_types = false;
        let mut gained = Vec::new();
        let mut all_types = false;
        // "Becomes a legendary 0/0 Elemental creature with haste named Vitu-Ghazi".
        let mut supertype = None;
        let mut named = None;
        let mut lost = None;
        // "Becomes a 3/2 Construct artifact creature and loses flying".
        let mut dropped = Vec::new();
        for &modification in modifications {
            match modification {
                Modification::AddTypes(set) if creature.is_none() => creature = Some(set),
                // "Until end of turn, Arlinn becomes a 5/5 Werewolf creature with trample": the new
                // card type replaces the ones it had (see CR 205.1a).
                Modification::SetTypes(Types::CREATURE)
                    if creature.is_none() && objects == Objects::This =>
                {
                    creature = Some(Types::CREATURE);
                    sets_types = true;
                }
                Modification::SetBasePt(Amount::Fixed(p), Amount::Fixed(t)) if base.is_none() => {
                    base = Some((*p, *t));
                }
                Modification::SetColorWords(set) if colors.is_none() => {
                    colors = Some(color_words(set.read(&self.words)));
                }
                Modification::SetSubtypeWord(word) if subtypes.is_empty() => {
                    replaces = true;
                    subtypes.push(word.read(&self.words).name());
                }
                Modification::AddSubtypeWord(word) => {
                    subtypes.push(word.read(&self.words).name());
                }
                Modification::AddKeywords(set) => {
                    for keyword in keywords(set) {
                        if !gained.contains(&keyword) {
                            gained.push(keyword);
                        }
                    }
                }
                Modification::LoseKeywords(set) => dropped.extend(keywords(set)),
                Modification::AddEveryCreatureType if !all_types => all_types = true,
                Modification::AddSupertypes(set) if supertype.is_none() => supertype = Some(set),
                Modification::SetName(name) if named.is_none() => named = Some(name),
                Modification::RemoveSubtype(set) if lost.is_none() => lost = Some(set),
                Modification::Grant(ix)
                    if (is_land || objects == Objects::This) && granted.is_none() =>
                {
                    granted = Some(ix);
                }
                Modification::Control
                | Modification::AddTypes(_)
                | Modification::AddSupertypes(_)
                | Modification::RemoveSupertypes(_)
                | Modification::RemoveSubtype(_)
                | Modification::RemoveTypes(_)
                | Modification::SetTypes(_)
                | Modification::SetSubtypeWord(_)
                | Modification::SetLandTypeWords(_)
                | Modification::Grant(_)
                | Modification::DefinePt { .. }
                | Modification::ModifyPt(..)
                | Modification::ModifyPtLarge(..)
                | Modification::MultiplyPt { .. }
                | Modification::ModifyPtBy { .. }
                | Modification::LoseAllAbilities
                | Modification::LoseNonManaAbilities
                | Modification::LoseCreatureTypes
                | Modification::LoseLandTypes
                | Modification::LoseAbility(_)
                | Modification::LoseThisAbility
                | Modification::LoseProtectionFrom(_)
                | Modification::LoseProtection
                | Modification::LoseBandsWithOther
                | Modification::LoseWard
                | Modification::LoseLandwalk
                | Modification::CantHaveKeywords(_)
                | Modification::SetColorWords(_)
                | Modification::AddColorWords(_)
                | Modification::Chosen { .. }
                | Modification::SetBasePt(..)
                | Modification::SwitchPt
                | Modification::AddProtection(_)
                | Modification::GrantEscape
                | Modification::SnowLandwalkOfChosenType
                | Modification::HexproofFromChosenColor
                | Modification::ColorOfManaProduced
                | Modification::HexproofFromOwnColors
                | Modification::GrantRetrace
                | Modification::GrantJumpStart
                | Modification::GrantEscapeFor(_)
                | Modification::GrantEscapeAt { .. }
                | Modification::GrantBeamMeUp { .. }
                | Modification::GrantMiracle(_)
                | Modification::GrantMiracleReduced(_)
                | Modification::BorrowKeywords { .. }
                | Modification::BorrowProtection(_)
                | Modification::BorrowColorProtection(_)
                | Modification::StickerAbilities(_)
                | Modification::GrantDredge(_)
                | Modification::GrantMayhem
                | Modification::GrantFlashback { .. }
                | Modification::GrantToCards(_)
                | Modification::GrantEncoreForManaValue
                | Modification::SetName(_)
                | Modification::AllNames(_)
                | Modification::CopyEntryChoice
                | Modification::FullTextOfGraveyardTop { .. }
                | Modification::ReadColorWordsAsChosen
                | Modification::ControlBy(_)
                | Modification::ControlledByMonarch
                | Modification::SetBasePower(_)
                | Modification::SetBaseToughness(_)
                | Modification::Lend(_)
                | Modification::AddEveryBasicLandType
                | Modification::AddEveryNonbasicLandType
                | Modification::AddEveryLandType
                | Modification::GrantOthers
                | Modification::AddEveryCreatureType
                | Modification::CopyCreatureTypesFrom(_) => return None,
            }
        }
        let creature = creature?;
        // "Becomes a creature with haste and "This creature's power and toughness are each equal
        // to the number of lands you control."": what it gains says its size.
        let sized = base.is_none() && granted.is_some_and(|ix| self.grants_a_size(ix));
        if base.is_none() && !sized {
            return None;
        }
        let plain = gained.is_empty() && granted.is_none() || sized;
        // "This land becomes a 3/3 creature with vigilance and all creature types."
        let only_has = colors.is_none() && all_types;
        // "Target artifact you control becomes a 5/5 creature in addition to its other types."
        let also = !is_land
            && subtypes.is_empty()
            && creature == Types::CREATURE
            && !sets_types
            && colors.is_none()
            && !all_types
            && base.is_some()
            && gained.is_empty()
            && granted.is_none()
            && matches!(objects, Objects::Target(_));
        if !creature.contains(Types::CREATURE)
            || (subtypes.is_empty() && !also && !(is_land && (plain || only_has)))
            || self.is_plural(objects)
            || replaces && is_land && !said_after && !creature.contains(Types::ARTIFACT)
        {
            return None;
        }
        // "It becomes a 0/0 Bird creature with flying in addition to its other types": a
        // creature type added to what has no creature type of its own to replace.
        let added = also || !replaces && !sets_types && !is_land && !subtypes.is_empty();
        // "Target creature becomes a blue Serpent with base power and toughness 5/5": a
        // replaced creature type on what is a creature already.
        let is_creature = self.targets_a_creature(objects)
            || objects == Objects::This
                && (self.face).is_some_and(|face| face.types.contains(Types::CREATURE));
        if replaces
            && let Some((power, toughness)) = base
            && creature == Types::CREATURE
            && granted.is_none()
            && dropped.is_empty()
            && !all_types
            && is_creature
        {
            let mut words = colors.clone().into_iter().collect::<Vec<_>>();
            words.extend(subtypes.iter().map(|&subtype| subtype.to_owned()));
            let who = self.objects(objects);
            let what = with_article(&words.join(" "));
            let mut text =
                format!("{who} becomes {what} with base power and toughness {power}/{toughness}");
            if !gained.is_empty() {
                text.push_str(" and gains ");
                text.push_str(&list(&gained, "and"));
            }
            return Some((text, false));
        }
        // "Other Clues you control become 6/6 Plant creatures", unless the card says each.
        let several = if self.says_each() {
            None
        } else {
            self.others_together(objects)
        };
        let plural = several.is_some();
        self.plural |= plural;
        let who = several.unwrap_or_else(|| self.objects(objects));
        let mut words: Vec<_> = (base.iter())
            .map(|(power, toughness)| format!("{power}/{toughness}"))
            .collect();
        if let Some(set) = supertype {
            for (at, word) in supertypes(set).into_iter().enumerate() {
                words.insert(at, word.clone());
            }
        }
        words.extend(colors);
        words.extend(subtypes.into_iter().map(str::to_owned));
        words.extend(types(creature).iter().map(ToString::to_string));
        let mut text = if plural {
            format!("{who} become {}s", words.join(" "))
        } else {
            format!("{who} becomes {}", with_article(&words.join(" ")))
        };
        let mut has = gained;
        if all_types {
            has.push("all creature types".into());
        }
        // "Becomes a Monk Avatar creature in addition to its other types and gains "This
        // creature's power and toughness are each equal to ..."": the size is said last.
        let size = granted
            .filter(|_| sized && added)
            .map(|ix| self.granted(ix));
        if let Some(ix) = granted
            && size.is_none()
        {
            has.push(self.granted(ix));
        }
        if !has.is_empty() {
            text.push_str(" with ");
            text.push_str(&list(&has, "and"));
        }
        if let Some(name) = named {
            text.push_str(" named ");
            text.push_str(name);
        }
        if added {
            text.push_str(if plural {
                " in addition to their other types"
            } else {
                " in addition to its other types"
            });
        }
        if let Some(size) = size {
            text.push_str(" and gains ");
            text.push_str(&size);
        }
        // "This permanent becomes a 4/4 Spirit artifact creature that's no longer an Equipment."
        if let Some(subtype) = lost {
            text.push_str(" that's no longer ");
            text.push_str(&with_article(subtype.name()));
        }
        if !dropped.is_empty() {
            text.push_str(if plural { " and lose " } else { " and loses " });
            text.push_str(&list(&dropped, "and"));
        }
        // A following "it's still a land" says it.
        Some((text, is_land && !said_after))
    }

    pub(in crate::render::modify) fn animated_artifact_subtypes(
        &self,
        animated: Option<(Amount, Amount)>,
        modifications: &[Modification],
    ) -> Vec<String> {
        if !matches!(animated, Some((Amount::Fixed(_), Amount::Fixed(_)))) {
            return Vec::new();
        }
        modifications
            .iter()
            .filter_map(|m| match m {
                Modification::AddSubtypeWord(word) => {
                    Some(word.read(&self.words).name().to_owned())
                }
                _ => None,
            })
            .collect()
    }

    /// Whether the granted ability at `ix` sets its own permanent's base power and toughness.
    fn grants_a_size(&self, ix: crate::GrantIx) -> bool {
        (self.face.and_then(|face| face.grants.get(ix.index())))
            .and_then(crate::Ability::layer)
            .is_some_and(|spec| {
                spec.affected == Objects::This
                    && matches!(spec.modifications, [Modification::SetBasePt(..)])
            })
    }

    /// Whether `objects` is a target that the text calls a creature.
    fn targets_a_creature(&mut self, objects: Objects) -> bool {
        let Objects::Target(spec) = objects else {
            return false;
        };
        let Some(&spec) = self.targets.get(spec.index()) else {
            return false;
        };
        self.target_phrase(spec).starts_with("target creature")
    }

    /// Whether `objects` is a target that the text calls a land.
    fn targets_a_land(&mut self, objects: Objects) -> bool {
        let Objects::Target(spec) = objects else {
            return false;
        };
        let Some(&spec) = self.targets.get(spec.index()) else {
            return false;
        };
        spec.kind == TargetKind::Permanent && requires_land(spec.filter)
            || self.target_phrase(spec).starts_with("target land")
    }

    /// Whether an ability of the face has its controller choose a Cave, the land that is then
    /// called "it".
    fn chooses_a_cave(&self) -> bool {
        let cave = |effect: &Effect| {
            matches!(
                effect,
                Effect::Choose {
                    among: Objects::All { filter: Filter::All(all), .. },
                    ..
                } if all.contains(&Filter::Subtype(Subtype::Cave))
            )
        };
        let abilities = self.face.into_iter().flat_map(|face| face.abilities);
        abilities
            .filter_map(crate::Ability::modes)
            .flat_map(|modal| modal.modes)
            .any(|mode| mode.effect.any(&cave))
    }
}

/// Whether this filter requires every object it matches to be a land.
fn requires_land(filter: Filter) -> bool {
    match filter {
        Filter::Types(types) => types == Types::LAND,
        Filter::All(parts) => parts.iter().copied().any(requires_land),
        Filter::AnyOf(parts) => !parts.is_empty() && parts.iter().copied().all(requires_land),
        _ => false,
    }
}

pub(in crate::render::modify) fn animated_artifact_phrase(
    base: (Amount, Amount),
    added_subtypes: &[String],
    plural: bool,
) -> Option<String> {
    let (Amount::Fixed(p), Amount::Fixed(t)) = base else {
        return None;
    };
    if added_subtypes.is_empty() {
        return None;
    }
    let subtypes = added_subtypes.join(" ");
    Some(if plural {
        format!("become {p}/{t} {subtypes} artifact creatures in addition to their other types")
    } else {
        format!("becomes a {p}/{t} {subtypes} artifact creature in addition to its other types")
    })
}
