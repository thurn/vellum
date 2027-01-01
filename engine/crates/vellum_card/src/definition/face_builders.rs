//! The builders a card file writes a face with.

use super::Face;
use crate::ability::Ability;
use crate::characteristics::Colors;
use crate::characteristics::Keywords;
use crate::characteristics::Subtypes;
use crate::characteristics::Supertypes;
use crate::characteristics::Types;
use crate::cost::CastingOption;
use crate::cost::CostPart;
use crate::definition::CardDef;
use crate::definition::FlavorWord;
use crate::definition::Shape;
use crate::effect::Condition;
use crate::effect::CopyException;
use crate::mana::ManaCost;
use crate::words::SubtypeWords;

/// What a definition says of a face, starting from [`Face::EMPTY`]. A card file's face starts
/// instead from its `printed::` constant, which its crate's build script generates from the
/// card store with the builders that set printed characteristics, and adds its abilities.
impl Face {
    /// The name of a back face ([`Face::name`]).
    #[must_use]
    pub const fn named(self, name: &'static str) -> Face {
        Face { name, ..self }
    }

    #[must_use]
    pub const fn cost(self, cost: ManaCost) -> Face {
        Face {
            cost,
            has_mana_cost: true,
            ..self
        }
    }

    /// Sets [`Face::card_cost`], which the generated printed faces do.
    #[must_use]
    pub const fn card_cost(self, cost: ManaCost) -> Face {
        Face {
            card_cost: Some(cost),
            ..self
        }
    }

    #[must_use]
    pub const fn supertypes(self, supertypes: Supertypes) -> Face {
        Face { supertypes, ..self }
    }

    #[must_use]
    pub const fn types(self, types: Types) -> Face {
        Face { types, ..self }
    }

    #[must_use]
    pub const fn subtypes(self, subtypes: Subtypes) -> Face {
        Face {
            subtypes: SubtypeWords::new(subtypes),
            ..self
        }
    }

    #[must_use]
    pub const fn colors(self, colors: Colors) -> Face {
        Face { colors, ..self }
    }

    /// A creature's printed power and toughness.
    #[must_use]
    pub const fn power_toughness(self, power: i8, toughness: i8) -> Face {
        Face {
            power: Some(power),
            toughness: Some(toughness),
            ..self
        }
    }

    #[must_use]
    pub const fn keywords(self, keywords: Keywords) -> Face {
        Face { keywords, ..self }
    }

    /// The defense printed on a battle ([CR 210.1]).
    ///
    /// [CR 210.1]: https://yawgatog.com/resources/magic-rules/#R2101
    #[must_use]
    pub const fn defense(self, defense: u8) -> Face {
        Face {
            defense: Some(defense),
            ..self
        }
    }

    /// The card of this one face, named as the face is: `Printed::CardName.abilities(..)
    /// .card()`, where the face starts from a card of one face, which its generated
    /// characteristics name. A card with a different shape is built with [`card_with_shape`](crate::card_with_shape).
    ///
    /// It does not run [`CardDef::check`]: in a `static` the compiler would interpret the whole
    /// check for each card in every build, which was a quarter of the time a set crate took to
    /// compile. Clippy checks each card of a set crate instead, in a constant that
    /// `vellum_card_build` generates, and a test of `vellum_cards` checks every card and token.
    ///
    /// # Panics
    ///
    /// As the definition compiles, when the face has no name.
    pub const fn card(&'static self) -> CardDef {
        assert!(
            !self.name.is_empty(),
            "a face with no name makes no card: use `card_with_shape` for a multi-face card"
        );
        CardDef {
            name: self.name,
            shape: Shape::Single,
            faces: std::slice::from_ref(self),
            tokens: &[],
        }
    }

    #[must_use]
    pub const fn abilities(self, abilities: &'static [Ability]) -> Face {
        Face { abilities, ..self }
    }

    /// Drops the printed power and toughness, for a token whose creating effect gives it an
    /// ability that sets them and no numbers of its own, though the printing its definition
    /// starts from shows some. Only what the effect says is copiable ([CR 111.3]): "The
    /// spell or ability that creates a token may define the values of any number of
    /// characteristics for the token." A creature token without that ability is then 0/0.
    ///
    /// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
    #[must_use]
    pub const fn without_power_toughness(self) -> Face {
        Face {
            power: None,
            toughness: None,
            ..self
        }
    }

    /// The alternative and additional costs it may be cast with ([`Face::casting`]).
    #[must_use]
    pub const fn casting(self, casting: &'static [CastingOption]) -> Face {
        Face { casting, ..self }
    }

    /// Whether this is the face of a legendary instant or sorcery, which only a player who
    /// controls a legendary creature or planeswalker may cast (see CR 205.4e). Its card says so in
    /// reminder text alone, so its definition says nothing.
    pub fn is_legendary_spell(&self) -> bool {
        self.supertypes.contains(Supertypes::LEGENDARY)
            && self.types.intersects(Types::INSTANT.union(Types::SORCERY))
    }

    /// "As long as [condition] and this card is in your graveyard, it has flashback [cost]."
    /// (Viral Spawning): the flashback cost is among [`Face::casting`], and the card can be
    /// cast for it only while the condition holds for the player who would cast it
    /// ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "'Flashback
    /// [cost]' means 'You may cast this card from your graveyard". Any other way of casting it
    /// is not limited. The card has flashback only in a graveyard while the condition holds for
    /// its owner, which is also what a filter for cards with flashback asks. The condition
    /// compares players' counters, and the card check refuses any other.
    #[must_use]
    pub const fn flashback_only_if(self, condition: &'static Condition) -> Face {
        Face {
            cast_condition: Some(condition),
            cast_condition_of_flashback: true,
            ..self
        }
    }

    /// "Cast this spell only …" ([`Face::cast_condition`]).
    #[must_use]
    pub const fn cast_only_if(self, condition: &'static Condition) -> Face {
        Face {
            cast_condition: Some(condition),
            ..self
        }
    }

    /// "If [condition], you may cast this spell as though it had flash" ([`Face::flash_if`]).
    #[must_use]
    pub const fn flash_if(self, condition: &'static Condition) -> Face {
        Face {
            flash_if: Some(condition),
            ..self
        }
    }

    /// "As an additional cost to cast this spell, [parts]" ([`Face::additional_cost`]).
    #[must_use]
    pub const fn additional_cost(self, additional_cost: &'static [CostPart]) -> Face {
        Face {
            additional_cost,
            ..self
        }
    }

    /// The abilities it grants to another object ([`Face::grants`]).
    #[must_use]
    pub const fn grants(self, grants: &'static [Ability]) -> Face {
        Face { grants, ..self }
    }

    /// The face grants its own abilities but the last, which gives them to another object:
    /// "it gains this card's other abilities" ([`crate::Modification::GrantOthers`]). Call it
    /// after [`Face::abilities`]. A card that prints the granting ability before another one
    /// has no builder yet.
    #[must_use]
    pub const fn grants_its_others(self) -> Face {
        let Some((_, others)) = self.abilities.split_last() else {
            panic!("the face lists the ability that grants the others");
        };
        self.grants(others)
    }

    /// The exceptions its copies are made with ([`Face::excepts`]).
    #[must_use]
    pub const fn excepts(self, excepts: &'static [CopyException]) -> Face {
        Face { excepts, ..self }
    }

    /// The flavor words its abilities begin with ([`Face::flavor_words`]).
    #[must_use]
    pub const fn flavor_words(self, flavor_words: &'static [FlavorWord]) -> Face {
        Face {
            flavor_words,
            ..self
        }
    }

    /// A token no printing is linked for ([`Face::unprinted`]).
    #[must_use]
    pub const fn unprinted(self) -> Face {
        Face {
            unprinted: true,
            ..self
        }
    }

    /// A token the creating card only names ([`Face::named_only`]).
    #[must_use]
    pub const fn named_only(self) -> Face {
        Face {
            named_only: true,
            ..self
        }
    }

    /// The anchor words of "As this enchantment enters, choose Sultai or Abzan", in the order
    /// printed ([`crate::ChosenKind::Anchor`]). [`Ability::anchored`] marks the abilities. Or the
    /// words that each player chooses one of ([`crate::ChosenKind::WordOfEach`]).
    #[must_use]
    pub const fn anchors(self, anchors: &'static [&'static str]) -> Face {
        Face { anchors, ..self }
    }
}
