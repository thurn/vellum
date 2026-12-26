//! The cards exiled with a permanent, and mana of each color among them
//! ([`crate::Term::EACH_EXILED_COLOR`]).

use crate::effect::{Objects, Players};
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
