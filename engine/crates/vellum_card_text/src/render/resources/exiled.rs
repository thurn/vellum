//! The cards exiled with a permanent, and mana of each color among them
//! ([`crate::Term::EACH_EXILED_COLOR`]).

use crate::Designation;
use crate::continuous::{EntryAction, Rewrite};
use crate::effect::{Effect, Objects, Players};
use crate::render::Ctx;
use crate::render::filters::Kind;

impl Ctx {
    /// "The cards exiled with this artifact", or of a permanent that a craft ability of the card
    /// makes, "the exiled cards used to craft it" (see CR 702.167c), which names the permanent as
    /// `crafted` does.
    pub(in crate::render) fn exiled_with_this(&self, crafted: &str) -> String {
        if self.crafted {
            format!("the exiled cards used to craft {crafted}")
        } else {
            format!("the cards exiled with {}", self.this)
        }
    }

    /// The cards that spells may be cast from among: "cards exiled with this artifact", said with no
    /// "the" there, and any others as [`Ctx::objects`] says them.
    pub(in crate::render) fn offered(&mut self, cards: Objects) -> String {
        let said = self.objects(cards);
        match (cards, said.strip_prefix("the cards ")) {
            (Objects::ExiledWithThis, Some(rest)) => format!("cards {rest}"),
            _ => said,
        }
    }

    /// Whether one card at most is exiled with the object, which its abilities call "the exiled
    /// card": one a search, hideaway or a cost of it exiles, or one it exiles as it enters.
    pub(in crate::render) fn exiles_one_card(&self) -> bool {
        self.searches_into_exile()
            || self.costs_exiled_card()
            || self.exiles_one_as_it_enters()
            || self.hides_a_card()
            || self.imprints_one_chosen_card()
    }

    /// Whether the face has hideaway, which exiles one of the cards looked at (see CR 702.75a).
    fn hides_a_card(&self) -> bool {
        let mut abilities = self.face.into_iter().flat_map(|face| face.abilities);
        abilities.any(|ability| ability.hideaway_count().is_some())
    }

    /// Whether an imprint ability of the face exiles one card that its player chooses: "Imprint —
    /// When this artifact enters, you may exile a nonland card from your hand." So does one that
    /// targets the card, "you may exile target card from a graveyard", and one that chooses it from
    /// a revealed hand once "you do".
    fn imprints_one_chosen_card(&self) -> bool {
        let mut abilities = self.face.into_iter().flat_map(|face| face.abilities);
        abilities.any(|ability| {
            ability.designation() == Designation::Imprint
                && matches!(ability.body(), crate::Behavior::Data(effect) if imprints_one(effect))
        })
    }

    /// Whether the face says "As this enters, exile a card from a graveyard" or "your graveyard".
    fn exiles_one_as_it_enters(&self) -> bool {
        let mut abilities = self.face.into_iter().flat_map(|face| face.abilities);
        abilities.any(|ability| {
            ability.replacement().is_some_and(|replacement| {
                matches!(
                    replacement.rewrite,
                    Rewrite::ForEach {
                        action: EntryAction::ExileOneFromAnyGraveyard
                            | EntryAction::ExileOneFromYourGraveyard,
                        ..
                    }
                )
            })
        })
    }

    /// Whether the face links the card it exiles to a token it creates
    /// ([`crate::KeywordEffect::LinkExiled`]), whose own ability then names "the exiled card".
    pub(in crate::render) fn links_what_it_exiles(&self) -> bool {
        self.face
            .is_some_and(|face| face.abilities.iter().any(crate::Ability::links_exiled))
    }

    /// "If a card is exiled with Ugin's Labyrinth", or "if it's a creature card" of the one card
    /// that a search of this object exiles (The Creation of Avacyn).
    pub(in crate::render) fn one_is_exiled_with_this(
        &mut self,
        objects: Objects,
    ) -> Option<String> {
        match objects {
            Objects::ExiledWithThis => Some(format!(
                "a card is exiled with {}",
                self.objects(Objects::This)
            )),
            Objects::Matching(&Objects::ExiledWithThis, filter) if self.searches_into_exile() => {
                let card = Kind::Card(None);
                Some(format!("it's {}", self.noun(filter, card).indefinite(card)))
            }
            // "As long as a card exiled with this creature is a creature card".
            Objects::Matching(&Objects::ExiledWithThis, filter) => {
                let card = Kind::Card(None);
                Some(format!(
                    "a card exiled with {} is {}",
                    self.objects(Objects::This),
                    self.noun(filter, card).indefinite(card)
                ))
            }
            _ => None,
        }
    }

    /// "For each color among the exiled cards used to craft this creature, add one mana of that
    /// color."
    pub(super) fn each_exiled_color(&mut self, player: Players) -> String {
        let cards = self.exiled_with_this(&self.this);
        let add = self.clause(player, ("add", "adds"), |_| {
            "one mana of that color".to_owned()
        });
        format!("for each color among {cards}, {add}")
    }

    /// "For each color among monocolored permanents you control, add one mana of that
    /// color." ([`crate::Term::EACH_MONOCOLORED_COLOR`]).
    pub(super) fn each_monocolored_color(&mut self, player: Players) -> String {
        let add = self.clause(player, ("add", "adds"), |_| {
            "one mana of that color".to_owned()
        });
        format!("for each color among monocolored permanents you control, {add}")
    }

    /// "For each color among permanents you control, add one mana of that color."
    pub(super) fn each_color_among_yours(&mut self, player: Players) -> String {
        let add = self.clause(player, ("add", "adds"), |_| {
            "one mana of that color".to_owned()
        });
        format!("for each color among permanents you control, {add}")
    }
}

/// Whether `effect` exiles one chosen card, or one target, linked to its source.
fn imprints_one(effect: &Effect) -> bool {
    match effect {
        Effect::Sequence(
            [
                Effect::Choose { prompt, .. },
                Effect::ExileLinked(Objects::Those) | Effect::ExileUntilThisLeaves(Objects::Those),
            ],
        ) => prompt.most == 1,
        Effect::Sequence([Effect::May { .. }, Effect::If { then, .. }]) => imprints_one(then),
        Effect::May {
            effect: Effect::ExileLinked(Objects::Target(_)),
            ..
        } => true,
        _ => false,
    }
}
