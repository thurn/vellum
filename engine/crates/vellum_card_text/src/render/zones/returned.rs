//! Returning every card of a kind from your graveyard: "return all land cards from your
//! graveyard to the battlefield tapped".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{a_types, capitalized, keywords, list, with_article};
use crate::Behavior;
use crate::continuous::Modification;
use crate::effect::build::onto_battlefield_under;
use crate::effect::{Amount, Effect, Found, Objects, Players, PutOnto};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::{Reference, ReferenceNoun, Subtype, Types, Words};

impl Ctx {
    /// "Put those cards onto the battlefield under your control": every card that the searches of
    /// another player's library, one for each of some objects, found and left there. None was on
    /// the battlefield before, so none returns.
    pub(in crate::render) fn puts_what_searches_found(
        &mut self,
        onto: &PutOnto,
    ) -> Option<Vec<String>> {
        let searches = |effect: &Effect| {
            matches!(
                effect,
                Effect::ForEachObject {
                    effect: Effect::SearchZones {
                        found: Found::KeepWithoutShuffle,
                        ..
                    },
                    ..
                }
            )
        };
        let found = *onto == onto_battlefield_under(Objects::Those, Players::You)
            && matches!(self.ability?.body(), Behavior::Data(effect) if effect.any(&searches));
        found.then(|| {
            vec![self.clause(Players::You, ("put", "puts"), |_| {
                "those cards onto the battlefield under your control".to_owned()
            })]
        })
    }

    /// What one permanent enters as, where the text gives it a color or a name.
    pub(super) fn one_as_entering(&mut self, changed: &[Modification]) -> Option<String> {
        (self.colored_as_entering(changed))
            .or_else(|| self.remade_as_entering(changed))
            .or_else(|| self.named_as_entering(changed))
    }

    /// "It's a green Mutant with base power and toughness 3/3": the color, creature type and size
    /// that replace its own.
    fn remade_as_entering(&self, changed: &[Modification]) -> Option<String> {
        let [
            Modification::SetColorWords(colors),
            Modification::SetSubtypeWord(word),
            Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)),
        ] = changed
        else {
            return None;
        };
        let colors = list(&self.color_names(*colors), "and");
        let what = with_article(&format!("{colors} {}", word.read(&self.words).name()));
        Some(format!(
            "it's {what} with base power and toughness {power}/{toughness}"
        ))
    }

    /// The names of `colors`, in the order of the color wheel.
    fn color_names(&self, colors: crate::ColorWords) -> Vec<String> {
        let colors = colors.read(&self.words);
        (crate::Colors::EACH.iter().zip(crate::Colors::NAMES))
            .filter(|&(&color, _)| colors.intersects(color))
            .map(|(_, name)| name.to_lowercase())
            .collect()
    }

    /// "They are 5/5 Elemental creatures in addition to their other types", "it's a 1/1 Spirit
    /// creature with flying in addition to its other types": a card that enters as a creature of
    /// a fixed size as well. None for any other change.
    pub(super) fn creature_as_entering(
        &self,
        changed: &[Modification],
        plural: bool,
    ) -> Option<String> {
        let [
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtypeWord(word),
            keywords_added @ ..,
            Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)),
        ] = changed
        else {
            return None;
        };
        let with = match keywords_added {
            [] => String::new(),
            [Modification::AddKeywords(set)] => format!(" with {}", list(&keywords(*set), "and")),
            _ => return None,
        };
        let word = word.read(&self.words).name();
        Some(if plural {
            format!(
                "they are {power}/{toughness} {word} creatures{with} in addition to their other \
                 types"
            )
        } else {
            format!(
                "it's a {power}/{toughness} {word} creature{with} in addition to its other types"
            )
        })
    }

    /// "That creature is a black Zombie in addition to its other colors and types." With a color set
    /// in place of the others, "that creature is black and is a Nightmare in addition to its other
    /// creature types."
    fn colored_as_entering(&self, changed: &[Modification]) -> Option<String> {
        let (colors, set, word) = match changed {
            [
                Modification::AddColorWords(colors),
                Modification::AddSubtypeWord(word),
            ] => (colors, false, word),
            [
                Modification::SetColorWords(colors),
                Modification::AddSubtypeWord(word),
            ] => (colors, true, word),
            _ => return None,
        };
        let colors = self.color_names(*colors);
        let word = word.read(&self.words).name();
        if set {
            return Some(format!(
                "that creature is {} and is {} in addition to its other creature types",
                list(&colors, "and"),
                with_article(word)
            ));
        }
        Some(format!(
            "that creature is a {} {word} in addition to its other colors and types",
            list(&colors, "and")
        ))
    }

    /// When both branches return the same cards, name them once, then describe what
    /// they are as they enter if the condition holds.
    pub(in crate::render) fn return_as_creatures(
        &mut self,
        condition: crate::Condition,
        then: &crate::Effect,
        otherwise: Option<&crate::Effect>,
    ) -> Option<Vec<String>> {
        use crate::effect::build::onto_battlefield;

        if let Some(clauses) = self.attached_if_still_there(condition, then, otherwise) {
            return Some(clauses);
        }
        let (Effect::PutOntoBattlefield(onto), Effect::ReturnToBattlefield(objects)) =
            (then, otherwise?)
        else {
            return None;
        };
        let [
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)),
        ] = onto.changed
        else {
            return None;
        };
        let plain = PutOnto {
            changed: &[],
            ..**onto
        };
        if plain != onto_battlefield(*objects) || !self.is_plural(*objects) {
            return None;
        }
        let mut clauses = self.return_to_battlefield(*objects, false, None);
        let condition = self.condition(condition);
        clauses.push(format!(
            "if {condition}, those permanents are {power}/{toughness} creatures in addition to \
             their other types"
        ));
        Some(clauses)
    }

    /// "If this creature is still on the battlefield, put that Aura card onto the battlefield attached
    /// to it. Otherwise, reveal the Aura card and put it into your hand", of the card that the search
    /// before it found.
    fn attached_if_still_there(
        &mut self,
        condition: crate::Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        use crate::effect::build::onto_battlefield;

        let (
            crate::Condition::OnBattlefield(Objects::This),
            Effect::PutOntoAttached {
                put,
                host: Filter::OneOf(Objects::This),
            },
            Effect::Sequence(
                [
                    Effect::Reveal(Objects::Those),
                    Effect::ReturnToHand(Objects::Those),
                ],
            ),
            Behavior::Data(body),
        ) = (condition, then, otherwise?, self.ability?.body())
        else {
            return None;
        };
        let found = std::cell::Cell::new(None);
        body.any(&|instruction| {
            if let Effect::Search {
                filter: Filter::All([kind, Filter::CouldEnchant(Objects::This)]),
                found: Found::KeepWithoutShuffle,
                ..
            } = instruction
            {
                found.set(Some(*kind));
            }
            false
        });
        let found = found.get()?;
        if **put != onto_battlefield(Objects::Those) {
            return None;
        }
        let kind = Kind::Card(None);
        let card = self.noun(found, kind).singular(kind);
        let this = self.this.clone();
        Some(vec![
            format!(
                "if {this} is still on the battlefield, put that {card} onto the battlefield \
                 attached to it"
            ),
            format!("otherwise, reveal the {card} and put it into your hand"),
        ])
    }

    /// "Return each creature card from your graveyard to the battlefield with a finality
    /// counter on it. Those creatures are Vampires in addition to their other types."
    pub(super) fn return_each_from_your_graveyard(
        &mut self,
        onto: &PutOnto,
        tapped: &str,
    ) -> Option<String> {
        let Objects::InZoneOf {
            zone: crate::Zone::Graveyard,
            players: Players::You,
            filter,
        } = onto.objects
        else {
            return None;
        };
        if onto.under.is_some() || onto.attacking.is_some() {
            return None;
        }
        // "Return all land cards from your graveyard to the battlefield tapped".
        if onto.changed.is_empty() {
            if !onto.counters.is_empty() {
                return None;
            }
            let kind = Kind::Card(None);
            let cards = self.noun(filter, kind).plural(kind);
            self.plural = true;
            return Some(format!(
                "return all {cards} from your graveyard to the battlefield{tapped}"
            ));
        }
        let Filter::Types(types) = filter else {
            return None;
        };
        if types != crate::Types::CREATURE
            || !matches!(onto.changed, [Modification::AddSubtypeWord(_)])
        {
            return None;
        }
        let counters = self.with_counters(onto, false);
        let changed = self.changed_as_entering(onto.changed, true)?;
        let changed = changed.replacen("they're ", "those creatures are ", 1);
        self.plural = true;
        Some(format!(
            "return each creature card from your graveyard to the battlefield{tapped}{counters}. \
             {}",
            capitalized(&changed)
        ))
    }

    /// "It's a land named Moon. It gains "{T}: Add {C}."": the one permanent that enters with only
    /// the card types and the name an effect gives it, and with the abilities it gains.
    fn named_as_entering(&mut self, changed: &[Modification]) -> Option<String> {
        let [
            Modification::SetTypes(set),
            Modification::SetName(name),
            grants @ ..,
        ] = changed
        else {
            return None;
        };
        let mut granted = Vec::new();
        for grant in grants {
            let Modification::Grant(ix) = grant else {
                return None;
            };
            granted.push(self.granted(*ix));
        }
        let named = format!("it's {} named {name}", a_types(*set));
        if granted.is_empty() {
            return Some(named);
        }
        Some(format!("{named}. It gains {}", granted.join(" and ")))
    }

    /// [`Self::put_onto_attached`], after "its controller chooses target creature one of their
    /// opponents controls" where the player a trigger carries chooses the host
    /// ([`crate::TargetSpec::creature_chosen_by_that_player`]).
    pub(in crate::render) fn attached_to_chosen(
        &mut self,
        put: &PutOnto,
        host: &Filter,
    ) -> Vec<String> {
        let text = self.put_onto_attached(put, host);
        if !matches!(self.targets, [spec] if spec.chosen_by_carried.is_some()) {
            return vec![text];
        }
        let from = "return this card from its owner's graveyard to ";
        vec![
            "its controller chooses target creature one of their opponents controls".to_owned(),
            text.replacen("return this card to ", from, 1).replacen(
                "attached to target creature",
                "attached to that creature",
                1,
            ),
        ]
    }

    /// Whether the ability's wording calls what it carries "that token".
    fn says_that_token(&self) -> bool {
        let token = Reference::That(ReferenceNoun::Token);
        self.wording
            .is_some_and(|wording| (wording.references().iter()).any(|&(_, word)| word == token))
    }

    /// "Return target Aura or Equipment card from your graveyard to the battlefield attached to
    /// a creature you control" ([`crate::Effect::PutOntoAttached`]).
    pub(in crate::render) fn put_onto_attached(&mut self, put: &PutOnto, host: &Filter) -> String {
        if let Some(text) = self.returned_each_attached(put, host) {
            return text;
        }
        let mut text = self.put_onto(put);
        // "Return this card to the battlefield attached to that creature": a card's own return
        // says nobody's control.
        if matches!(put.objects, Objects::ThisIn(_)) {
            for said in [" under your control", " under its owner's control"] {
                text = text.replacen(said, "", 1);
            }
        }
        // A host that can only be this permanent is named: "attached to this creature".
        let host = match *host {
            // "Return that card to the battlefield. If you do, return the other cards exiled this
            // way ... attached to that creature."
            Filter::OneOf(&Objects::Those) if matches!(put.objects, Objects::CarriedPart(_)) => {
                "that creature".to_owned()
            }
            // "Create a ... token. When you do, ... attached to that token."
            Filter::OneOf(Objects::Carried) if self.says_that_token() => "that token".to_owned(),
            // "Return this card to the battlefield under your control attached to that creature",
            // the one the instruction before had a player choose.
            Filter::OneOf(Objects::Those) if matches!(put.objects, Objects::ThisIn(_)) => {
                "that creature".to_owned()
            }
            Filter::OneOf(
                &objects @ (Objects::This
                | Objects::Target(_)
                | Objects::Carried
                | Objects::AttachedTo),
            ) => self.objects(objects),
            _ => self
                .noun(*host, Kind::Permanent)
                .indefinite(Kind::Permanent),
        };
        format!("{text} attached to {host}")
    }

    /// "For each of those tokens, you may put an Aura card from your hand and/or graveyard onto
    /// the battlefield attached to it" ([`crate::effect::ChoiceEffect::AttachToEach`]).
    pub(in crate::render) fn attach_to_each(
        &mut self,
        recipients: Objects,
        from: ZoneSet,
        filter: Filter,
    ) -> String {
        let each = if recipients == Objects::Those {
            "those tokens".to_owned()
        } else {
            self.objects(recipients)
        };
        let card = Kind::Card(None);
        let card = self.noun(filter, card).indefinite(card);
        let zones: Vec<&str> = [(Zone::Hand, "hand"), (Zone::Graveyard, "graveyard")]
            .into_iter()
            .filter(|&(zone, _)| from.contains(zone))
            .map(|(_, said)| said)
            .collect();
        let zones = zones.join(" and/or ");
        format!(
            "for each of {each}, you may put {card} from your {zones} onto the battlefield \
             attached to it"
        )
    }
}

/// Whether `among` is "Auras and Equipment you control" that could be attached to `host`: the
/// Auras that could enchant it, and every Equipment.
pub(in crate::render) fn could_attach(among: Objects, host: Objects) -> bool {
    let Objects::All {
        filter:
            Filter::All(
                [
                    Filter::AnyOf(
                        [
                            Filter::All(
                                [Filter::SubtypeWord(aura), Filter::CouldEnchant(enchanted)],
                            ),
                            Filter::SubtypeWord(equipment),
                        ],
                    ),
                    Filter::Whose(Players::You),
                ],
            ),
        ..
    } = among
    else {
        return false;
    };
    **enchanted == host
        && aura.read(&Words::NONE) == Subtype::Aura
        && equipment.read(&Words::NONE) == Subtype::Equipment
}
