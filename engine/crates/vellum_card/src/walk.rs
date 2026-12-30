//! Walking a definition: every [`Filter`], [`Amount`], [`Condition`], [`Objects`] and [`Players`] it
//! holds, wherever it holds one, for a check that must see them all, and every
//! [`Subtype`](crate::Subtype) it names.

mod ability;
mod condition;
mod cost_part;
mod effect;
mod expr;
mod filter;
mod filter_ix;
mod layer;
mod mana;
mod placed_counter;
mod rule_change;
mod worded;

pub use filter_ix::FilterIx;

use crate::characteristics::Subtypes;
use crate::continuous::Modification;
use crate::counter::CounterKind;
use crate::definition::CardDef;
use crate::effect::{Amount, ChoiceEffect, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::words::Words;

/// A part of a definition a walk meets: each filter, amount, condition, object and player
/// expression, and each counter kind an instruction or replacement places, those inside
/// another included.
#[derive(Clone, Copy, Debug)]
pub enum Node<'a> {
    Filter(&'a Filter),
    Amount(&'a Amount),
    Condition(&'a Condition),
    Objects(&'a Objects),
    Players(&'a Players),
    /// A counter kind an instruction or replacement effect places on an object or player.
    PlacedCounter(CounterKind),
}

/// What is done with each part met.
type Visit<'a> = &'a mut dyn FnMut(Node<'_>);

impl CardDef {
    /// Calls `visit` with every filter of the card's faces ([`CardDef::walk`]).
    pub fn filters(&self, visit: &mut dyn FnMut(&Filter)) {
        self.walk(&mut |node| {
            if let Node::Filter(filter) = node {
                visit(filter);
            }
        });
    }

    /// Calls `visit` with every filter, amount and condition of the card's faces: those of
    /// its abilities, of the abilities it grants and of the costs it is cast with, those
    /// inside them included. A token it makes is a card of its own ([`CardDef::tokens`]) and
    /// is not walked.
    pub fn walk(&self, visit: Visit) {
        for face in self.faces {
            for ability in face.abilities.iter().chain(face.grants) {
                ability.walk(visit);
            }
            for condition in [face.cast_condition, face.flash_if].into_iter().flatten() {
                condition.walk(visit);
            }
            for option in face.casting {
                if let Some(condition) = option.stated_condition() {
                    condition.walk(visit);
                }
            }
            let options = face.casting.iter().flat_map(|option| option.parts());
            for part in face.additional_cost.iter().chain(options) {
                part.walk(visit);
            }
        }
    }

    /// Calls `visit` with every set of subtypes an object of the card can have or a rule of
    /// it can ask about: each face's printed subtypes, each subtype a filter names
    /// ([`Filter::SubtypeWord`]) and each a continuous effect gives
    /// ([`Modification::AddSubtypeWord`], [`Modification::SetSubtypeWord`],
    /// [`Modification::SetLandTypeWords`]), in its static abilities or its effect data. The
    /// game numbers what this finds (`vellum_kernel`'s `GameTable`); a Rust body that names
    /// another subtype is read by nothing, so it names none a game does not.
    ///
    /// These are the words as printed ([`Words::NONE`]). A subtype that a text change makes
    /// a word read as is named by the card that changes the text: an effect that replaces
    /// one basic land type with another ([`Effect::ChangeText`]) names all five.
    pub fn subtypes(&self, visit: &mut dyn FnMut(Subtypes)) {
        let printed = &Words::NONE;
        for face in self.faces {
            visit(face.subtypes.read(printed).union(face.keywords.landwalk()));
        }
        self.given_subtypes(visit);
        let mut named = Subtypes::NONE;
        self.filters(&mut |filter| {
            if let Filter::SubtypeWord(word) = *filter {
                named = named.with(word.read(printed));
            }
        });
        visit(named);
    }

    /// Calls `visit` with every set of subtypes the card can give an object other than by a
    /// face's printed type line: a copy exception's added subtype, and each subtype a
    /// continuous effect of its static abilities, its grants or its effect data gives. These
    /// are [`CardDef::subtypes`] less the printed type lines and the subtypes only asked
    /// about, so an object whose face does not print a subtype that no card of its game gives
    /// this way never has it, whatever effects apply to it.
    pub fn given_subtypes(&self, visit: &mut dyn FnMut(Subtypes)) {
        for face in self.faces {
            // A copy exception's "is an Illusion in addition to its other types" (CR 707.9b).
            for change in face.excepts.iter().flat_map(|exception| exception.0) {
                if let crate::CopyChange::AddSubtype(subtype)
                | crate::CopyChange::CreatureType(subtype)
                | crate::CopyChange::OnlySubtype(subtype) = *change
                {
                    visit(Subtypes::of(&[subtype]));
                }
            }
            for ability in face.abilities.iter().chain(face.grants) {
                if let Some(spec) = ability.layer() {
                    for given in spec
                        .modifications
                        .iter()
                        .filter_map(Modification::granted_subtypes)
                    {
                        visit(given);
                    }
                }
                // "And as a Mutant in addition to its other types".
                if let Some(crate::Rewrite::EntersWithCountersAs(.., subtype)) =
                    ability.replacement().map(|r| r.rewrite)
                {
                    visit(Subtypes::of(&[subtype]));
                }
                // "It becomes a 7/7 Dinosaur creature in addition to its other types."
                if let Some(crate::Rewrite::EnterModified(changes)) =
                    ability.replacement().map(|r| r.rewrite)
                {
                    for given in changes.iter().filter_map(Modification::granted_subtypes) {
                        visit(given);
                    }
                }
                // Each mode of a modal spell has its own effect.
                for effect in ability.data_effects() {
                    visit(effect.subtypes());
                }
            }
        }
    }

    /// Calls `visit` with every token and emblem the effect data of the card's faces
    /// creates ([`Effect::CreateTokens`],
    /// [`Effect::Amass`], [`Effect::GetEmblem`], the Ring's emblems of an [`Effect::RingTempts`]
    /// ([`crate::designations::RING_LEVELS`]), the token a replacement adds
    /// ([`crate::Rewrite::PlusToken`], [`crate::Rewrite::PlusTokenTo`]) or offers instead ([`crate::Rewrite::MayCreateInstead`]), and the token of an [`Effect::Keyword`], such
    /// as fabricate's Servo): what the card must list among what it creates ([`CardDef::tokens`])
    /// for a game to have them.
    pub fn creates(&self, visit: &mut dyn FnMut(&'static CardDef)) {
        self.made(false, visit);
    }

    /// Calls `visit` with every emblem the effect data of the card's faces gives a player
    /// ([`Effect::GetEmblem`]): of what [`CardDef::creates`] visits, those whose abilities
    /// work in the command zone (see CR 114.4).
    pub fn emblems(&self, visit: &mut dyn FnMut(&'static CardDef)) {
        self.made(true, visit);
    }

    /// [`CardDef::creates`], or with `emblems_only` [`CardDef::emblems`].
    #[allow(clippy::too_many_lines, reason = "one branch per way of creating")]
    fn made(&self, emblems_only: bool, visit: &mut dyn FnMut(&'static CardDef)) {
        let visit = std::cell::RefCell::new(visit);
        for face in self.faces {
            // A modal spell's modes hold their own effects, which may create too.
            let abilities = face.abilities.iter().chain(face.grants);
            if !emblems_only {
                // "Those tokens plus a 1/1 green Frog creature token are created instead."
                for ability in abilities.clone() {
                    if let Some(crate::Replacement {
                        rewrite:
                            crate::Rewrite::PlusToken(token)
                            | crate::Rewrite::PlusTokenTo(_, token)
                            | crate::Rewrite::PlusTokenEach(token)
                            | crate::Rewrite::PreventAndCreateTokens(token)
                            | crate::Rewrite::PreventRemoveAndCreateTokens(_, token)
                            | crate::Rewrite::CreateInstead(token),
                        ..
                    }) = ability.replacement()
                    {
                        (visit.borrow_mut())(token.0);
                    }
                    if let Some(crate::Replacement {
                        rewrite: crate::Rewrite::ReplaceWithTokens(tokens),
                        ..
                    }) = ability.replacement()
                    {
                        for token in *tokens {
                            (visit.borrow_mut())(token.0);
                        }
                    }
                    for token in ability.tokens_instead() {
                        (visit.borrow_mut())(token.0);
                    }
                }
            }
            for effect in abilities.flat_map(crate::Ability::data_effects) {
                effect.any(&|instruction| {
                    if let Effect::GetEmblem { emblem: made, .. } = *instruction {
                        (visit.borrow_mut())(made);
                    } else if let Effect::RingTempts(_) = *instruction {
                        // The Ring's emblem, at each level it can reach (see CR 701.54c).
                        for made in &crate::designations::RING_LEVELS {
                            (visit.borrow_mut())(made);
                        }
                    } else if !emblems_only
                        && let Effect::CreateTokens { token: made, .. }
                        | Effect::Amass {
                            army: crate::Army { token: made, .. },
                            ..
                        } = *instruction
                    {
                        (visit.borrow_mut())(made);
                    } else if !emblems_only
                        && let Effect::CreateTokensOfEach { tokens, .. } = *instruction
                    {
                        for &made in tokens {
                            (visit.borrow_mut())(made);
                        }
                    } else if !emblems_only && let Effect::CreateSizedTokens(sized) = *instruction {
                        (visit.borrow_mut())(sized.token);
                    } else if !emblems_only
                        && let Effect::Bring(
                            crate::Bring::SizedTokensArriving(sized, _)
                            | crate::Bring::SizedTokensOfChosen(sized),
                        ) = *instruction
                    {
                        (visit.borrow_mut())(sized.token);
                    } else if !emblems_only
                        && let Effect::Bring(
                            crate::Bring::TokenWithStats { token, .. }
                            | crate::Bring::TokenWithSizeArriving { token, .. },
                        ) = *instruction
                    {
                        (visit.borrow_mut())(token);
                    } else if !emblems_only
                        && let Effect::CreateTokensWithCounters(made) = *instruction
                    {
                        (visit.borrow_mut())(made.token);
                    } else if !emblems_only && let Effect::CreateTokensBlocking(made) = *instruction
                    {
                        (visit.borrow_mut())(made.token);
                    } else if !emblems_only
                        && let Effect::CreateTokensAttachedToPlayer { token, .. } = *instruction
                    {
                        (visit.borrow_mut())(token);
                    } else if !emblems_only
                        && let Effect::Keyword(keyword) = *instruction
                        && let Some(made) = keyword.token()
                    {
                        (visit.borrow_mut())(made);
                    } else if !emblems_only
                        && let Effect::Choice(ChoiceEffect::CreateOneOf { tokens }) = *instruction
                    {
                        for made in tokens {
                            (visit.borrow_mut())(made);
                        }
                    } else if !emblems_only
                        && let Effect::Choice(
                            ChoiceEffect::TemptWithTokens { token, .. }
                            | ChoiceEffect::OfferTokensTogether { token, .. },
                        ) = *instruction
                    {
                        (visit.borrow_mut())(token);
                    }
                    false
                });
            }
        }
    }

    /// Calls `visit` with every token that an instruction of the card's faces offers its
    /// controller a choice of ([`ChoiceEffect::CreateOneOf`]), in the card's order, and before a
    /// face's those that a replacement of token creation offers
    /// ([`crate::Rewrite::MayCreateInstead`]).
    pub fn offers_tokens(&self, visit: &mut dyn FnMut(&'static CardDef)) {
        let visit = std::cell::RefCell::new(visit);
        for face in self.faces {
            let abilities = face.abilities.iter().chain(face.grants);
            for token in abilities.clone().flat_map(crate::Ability::tokens_instead) {
                (visit.borrow_mut())(token.0);
            }
            for effect in abilities.flat_map(crate::Ability::data_effects) {
                effect.any(&|instruction| {
                    if let Effect::Choice(ChoiceEffect::CreateOneOf { tokens }) = *instruction {
                        for token in tokens {
                            (visit.borrow_mut())(token);
                        }
                    }
                    false
                });
            }
        }
    }

    /// Calls `visit` with the name of every card that an instruction of the card's faces may copy
    /// by name ([`ChoiceEffect::ChooseUnchosenCardCopy`]), in the card's order.
    pub fn copies_by_name(&self, visit: &mut dyn FnMut(&'static str)) {
        let visit = std::cell::RefCell::new(visit);
        for face in self.faces {
            let abilities = face.abilities.iter().chain(face.grants);
            for effect in abilities.flat_map(crate::Ability::data_effects) {
                effect.any(&|instruction| {
                    if let Effect::Choice(ChoiceEffect::ChooseUnchosenCardCopy(names)) =
                        *instruction
                    {
                        for name in names {
                            (visit.borrow_mut())(name);
                        }
                    }
                    false
                });
            }
        }
    }

    /// Calls `visit` with each designation the effect data of the card's faces gives a
    /// player ([`Effect::TakeDesignation`]): the card must list the designation's definition
    /// among what it creates ([`CardDef::tokens`]) for a game to have its abilities.
    pub fn gives(&self, visit: &mut dyn FnMut(crate::PlayerDesignation)) {
        let visit = std::cell::RefCell::new(visit);
        for face in self.faces {
            let effects = face.abilities.iter().chain(face.grants);
            for effect in effects.flat_map(crate::Ability::data_effects) {
                effect.any(&|instruction| {
                    if let Effect::TakeDesignation { designation, .. } = *instruction {
                        (visit.borrow_mut())(designation);
                    }
                    false
                });
            }
        }
    }
}

#[cfg(test)]
mod tests;

impl CardDef {
    /// The condition on the permission to cast that one of this card's abilities grants
    /// ([`crate::CastTerms::only_if`]): "you may play it if you control a Kavu". A card grants
    /// one such condition.
    pub fn permit_condition(&self) -> Option<&'static crate::Condition> {
        self.permission(crate::Effect::permit_condition)
    }

    /// What takes off the increase in cost that the permission to cast one of this card's abilities
    /// grants has ([`crate::CastTerms::costs_more_unless`]). A card names one.
    pub fn permit_costs_more_unless(&self) -> Option<&'static crate::RuleChange> {
        self.permission(crate::Effect::permit_costs_more_unless)
    }

    /// The affinity that the permission to cast one of this card's abilities grants gives the spell
    /// cast under it ([`crate::CastTerms::with_affinity`]). A card names one.
    pub fn permit_affinity(&self) -> Option<&'static crate::RuleChange> {
        self.permission(crate::Effect::permit_affinity)
    }

    /// The spells that the permission to cast one of this card's abilities grants lets its player
    /// cast without paying their mana costs ([`crate::Effect::PermitCastFreeFor`]): "You may cast
    /// Equipment spells this way without paying their mana costs." A card names one such kind of
    /// spell.
    pub fn permit_free_for(&self) -> Option<&'static crate::Filter> {
        self.permission(crate::Effect::permit_free_for)
    }

    /// What `read` says of the first effect of this card's abilities that it says something of.
    fn permission<T>(&self, read: fn(&crate::Effect) -> Option<T>) -> Option<T> {
        (self.faces.iter())
            .flat_map(|face| face.abilities)
            .find_map(|ability| {
                if let crate::Behavior::Data(effect) = ability.body() {
                    return read(effect);
                }
                (ability.modes()?.modes.iter()).find_map(|mode| read(mode.effect))
            })
    }
}
