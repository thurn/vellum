//! One face of a card: its characteristics and abilities, the builders a card file writes
//! it with, and how its abilities are numbered.

use crate::ability::{Ability, AbilityKind};
use crate::characteristics::{Colors, Keywords, Subtypes, Supertypes, Types};
use crate::cost::{CastingOption, Castings, CostPart, KeyedGrants};
use crate::definition::{CardDef, FaceIx, FlavorWord, Shape};
use crate::effect::{Condition, CopyException};
use crate::iterate::OneAtATime;
use crate::mana::ManaCost;
use crate::words::SubtypeWords;

/// The characteristics printed on one face.
#[derive(Clone, Copy, Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each says one thing the card prints"
)]
pub struct Face {
    /// The name of a split half or a back face. Other front faces take [`CardDef::name`], which
    /// is the card's name wherever it is not a permanent or spell with another face up
    /// ([CR 712.6a](https://yawgatog.com/resources/magic-rules/#R7126a)): "While a
    /// double-faced card is outside the game or in a zone other than the battlefield or
    /// stack, it has only the characteristics of its front face."
    pub name: &'static str,
    pub cost: ManaCost,
    /// Whether it has a mana cost at all, which [`Face::cost`] sets. A face with none has
    /// [`ManaCost::NONE`] as its cost, as one whose cost is {0} does, and differs from it only
    /// here ([CR 202.1b]): "Some objects have no mana cost. This normally includes all land
    /// cards, any other cards that have no mana symbols where their mana cost would appear,
    /// tokens (unless the effect that creates them specifies otherwise), and nontraditional
    /// Magic cards." Living End and Ancestral Vision have no mana cost.
    ///
    /// [CR 202.1b]: https://yawgatog.com/resources/magic-rules/#R2021b
    pub has_mana_cost: bool,
    pub supertypes: Supertypes,
    pub types: Types,
    /// Its type line's subtypes, words of its text ([`crate::words`]).
    pub subtypes: SubtypeWords,
    /// The colors from the mana cost or color indicator, before characteristic-defining abilities.
    pub colors: Colors,
    pub power: Option<i8>,
    pub toughness: Option<i8>,
    pub loyalty: Option<u8>,
    /// A planeswalker's printed loyalty is X ([`Face::loyalty_x`]), and `loyalty` is `None`.
    pub loyalty_x: bool,
    pub defense: Option<u8>,
    pub keywords: Keywords,
    pub abilities: &'static [Ability],
    /// The alternative and additional costs it may be cast with, in the order its text lists
    /// them. A stack entry records the ones paid as a [`Castings`] set over this list.
    pub casting: &'static [CastingOption],
    /// The generated face eligibility and mana-value rule, cached for casting and queries.
    pub use_of_face: FaceUse,
    /// Whether this is the normal face of a card that has an Adventure ([`Shape::Adventure`]), so
    /// that a spell known only by the face it is cast with tells it
    /// ([`crate::Filter::HasAdventure`]). The Adventure itself does not have one.
    pub has_adventure: bool,
    /// "As an additional cost to cast this spell, [parts]"
    /// ([CR 118.8](https://yawgatog.com/resources/magic-rules/#R1188)): "An additional cost is
    /// a cost listed in a spell's rules text, or applied to a spell or ability from another
    /// effect, that its controller must pay at the same time they pay the spell's mana cost
    /// or the ability's activation cost." One its caster may decline is a
    /// [`CastingOption`] instead.
    pub additional_cost: &'static [CostPart],
    /// "Cast this spell only …" limits when casting can begin, even for an alternative
    /// cost (see [CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013)). Defiant
    /// Stand checks the current combat and Hewed Stone Retainers counts earlier spells.
    pub cast_condition: Option<&'static Condition>,
    /// Whether [`Face::cast_condition`] limits only casting for the face's printed flashback
    /// cost ([`Face::flashback_only_if`]).
    pub cast_condition_of_flashback: bool,
    /// The only zone the card may be cast from ([`Face::cast_only_from`]).
    pub cast_only_from: Option<crate::Zone>,
    /// "If ..., you may cast this spell as though it had flash": while the condition holds for
    /// the player who would cast it, the spell may be cast any time they could cast an instant
    /// ([CR 702.8a](https://yawgatog.com/resources/magic-rules/#R7028a)): "'Flash' means 'You
    /// may play this card any time you could cast an instant.'" It is read of the card in
    /// whatever zone it is cast from. Serpent of the Pass counts Lesson cards in your graveyard.
    pub flash_if: Option<&'static Condition>,
    /// Abilities this face grants to another object rather than has itself, such as the crew
    /// ability of Swift Reconfiguration's "Enchanted permanent is a Vehicle artifact with crew
    /// 5". [`Modification::Grant`](crate::Modification::Grant) names one by its index here.
    pub grants: &'static [Ability],
    /// The exceptions the copies its abilities make are made with, such as offspring's
    /// "except it's 1/1". [`Effect::CreateCopies`](crate::Effect::CreateCopies) names one by
    /// its index here, and a copy keeps that index and this card as an addition to its
    /// copiable values, so the exception itself is copied with them
    /// ([CR 707.9b](https://yawgatog.com/resources/magic-rules/#R7079b)): "Some copy effects
    /// modify a characteristic as part of the copying process. The final set of values for
    /// that characteristic becomes part of the copiable values of the copy."
    pub excepts: &'static [CopyException],
    /// The words printed in front of its abilities, or of a later paragraph of one of them
    /// ([`FlavorWord`]), each naming one of [`Face::abilities`] by its place ([CR 207.2d]): "Similar to ability words, flavor words appear in italics at the
    /// beginning of some abilities. ... they have no special rules meaning", as Tonberry's
    /// "Chef's Knife — During your turn, this creature has first strike and deathtouch." and
    /// Forgotten Realms cards' "Wild Magic Surge —" say. Only the card's text reads them.
    ///
    /// [CR 207.2d]: https://yawgatog.com/resources/magic-rules/#R2072d
    pub flavor_words: &'static [FlavorWord],
    /// How its abilities' text is worded, where Oracle text words one definition in two ways.
    /// Only the card's text reads them.
    pub wordings: &'static [super::Wording],
    /// A token face that the card creating it names without describing: "Create a Spellgorger
    /// Weird token." Only the card's text reads it.
    pub named_only: bool,
    /// A token face that its card file defines with [`crate::phrases::unprinted_token`], from the
    /// characteristics the creating effect gives it ([CR 111.3]): "The spell or ability that
    /// creates a token may define the values of any number of characteristics for the token."
    /// Only the view reads it, to draw the token from this definition rather than from another
    /// token's printing of the same name.
    ///
    /// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
    pub unprinted: bool,
    /// The anchor words its controller chooses among as it enters ([`Face::anchors`]).
    pub anchors: &'static [&'static str],
}

/// Rules derived from a card's shape for readers that already have one of its faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FaceUse {
    Playable,
    TransformingBack,
    Alternative,
    Fused,
    /// A Room with both doors unlocked or with neither, which only a permanent can be
    /// ([`Shape::Room`]).
    Doors,
    /// The prototyped characteristics of a single-faced card ([`Face::prototyped`]).
    Prototype,
    /// The combined back face of a meld pair ([`Shape::Melded`]).
    Melded,
    /// The bestowed characteristics of a single-faced card with bestow, at
    /// [`crate::FaceIx::BESTOWED`].
    Bestowed,
}

impl FaceUse {
    pub(crate) const fn of(shape: Shape, front: bool) -> Self {
        if matches!(shape, Shape::Melded) {
            Self::Melded
        } else if front || shape.can_cast_back() {
            Self::Playable
        } else if matches!(shape, Shape::Transforming) {
            Self::TransformingBack
        } else {
            Self::Alternative
        }
    }
}

impl Face {
    /// The face's colors in the absence of other effects.
    pub const fn defined_colors(&self) -> Colors {
        self.keywords.define_colors(self.colors)
    }

    /// The combined spell of a split card with fuse. Supply its spell ability with the
    /// left half's targets first and both halves' instructions in resolution order.
    /// The name is the whole card's display name. Rules queries read both half names.
    #[must_use]
    pub const fn fused(
        name: &'static str,
        left: &Self,
        right: &Self,
        abilities: &'static [Ability],
    ) -> Self {
        Self {
            name,
            cost: left.cost.plus(right.cost),
            supertypes: left.supertypes.union(right.supertypes),
            types: left.types.union(right.types),
            subtypes: left.subtypes.union(right.subtypes),
            colors: left.colors.union(right.colors),
            keywords: left.keywords.union(right.keywords),
            use_of_face: FaceUse::Fused,
            ..Self::EMPTY
                .abilities(abilities)
                .casting(&[CastingOption::Fuse])
        }
    }

    /// The prototyped characteristics of this face, which lists
    /// [`CastingOption::Prototype`]: the definition's next face, at [`FaceIx::PROTOTYPE`]. It
    /// has the option's mana cost, power and toughness, and the colors of that mana cost
    /// ([CR 719.3b]): "Both a prototyped spell and the permanent it becomes have only its
    /// alternative set of power, toughness, and mana cost characteristics. If that mana cost
    /// includes one or more colored mana symbols, the spell and the permanent it becomes are
    /// also that color or colors". Everything else is this face's ([CR 719.5]): "A prototype
    /// card's characteristics other than its power, toughness, and mana cost (and other than
    /// color) remain the same whether it was cast as a prototyped spell or cast normally."
    ///
    /// Copies read the face that is up, so a copy of a prototyped spell or permanent is
    /// prototyped too (see CR 719.3c and CR 719.3d).
    ///
    /// # Panics
    ///
    /// As the definition compiles, if this face lists no prototype.
    ///
    /// [CR 719.3b]: https://yawgatog.com/resources/magic-rules/#R7193b
    /// [CR 719.5]: https://yawgatog.com/resources/magic-rules/#R7195
    #[must_use]
    pub const fn prototyped(&self) -> Self {
        let mut i = 0;
        while i < self.casting.len() {
            if let CastingOption::Prototype {
                cost,
                power,
                toughness,
            } = self.casting[i]
            {
                let mut colors = Colors::NONE;
                let bits = cost.color_bits();
                let mut c = 0;
                while c < Colors::EACH.len() {
                    if bits & (1 << c) != 0 {
                        colors = colors.union(Colors::EACH[c]);
                    }
                    c += 1;
                }
                return Self {
                    name: self.name,
                    cost,
                    has_mana_cost: true,
                    supertypes: self.supertypes,
                    types: self.types,
                    subtypes: self.subtypes,
                    colors,
                    power: Some(power),
                    toughness: Some(toughness),
                    loyalty: self.loyalty,
                    loyalty_x: self.loyalty_x,
                    defense: self.defense,
                    keywords: self.keywords,
                    abilities: self.abilities,
                    casting: self.casting,
                    use_of_face: FaceUse::Prototype,
                    has_adventure: self.has_adventure,
                    additional_cost: self.additional_cost,
                    cast_condition: self.cast_condition,
                    cast_condition_of_flashback: self.cast_condition_of_flashback,
                    cast_only_from: self.cast_only_from,
                    flash_if: self.flash_if,
                    grants: self.grants,
                    excepts: self.excepts,
                    flavor_words: self.flavor_words,
                    wordings: self.wordings,
                    named_only: self.named_only,
                    unprinted: self.unprinted,
                    anchors: self.anchors,
                };
            }
            i += 1;
        }
        panic!("a prototyped face is made of a face that lists a prototype");
    }

    /// Whether this face lists [`CastingOption::Prototype`], so its definition supplies the
    /// prototyped face after it.
    pub const fn has_prototype(&self) -> bool {
        let mut i = 0;
        while i < self.casting.len() {
            if matches!(self.casting[i], CastingOption::Prototype { .. }) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// Whether this is a prototype card's prototyped face ([`Face::prototyped`]), which a
    /// cast chooses with its [`CastingOption::Prototype`] and only so.
    #[inline]
    pub const fn is_prototyped(&self) -> bool {
        matches!(self.use_of_face, FaceUse::Prototype)
    }

    /// Whether this is a transforming card's back face that is cast from a graveyard with the
    /// disturb its front face prints ([CR 702.146a]): "'Disturb [cost]' means 'You may cast
    /// this card transformed from your graveyard by paying [cost] rather than its mana cost.'"
    /// Such a back face lists the same [`Face::casting`] as its front, as a prototyped face
    /// does, because the front's ability is considered when the back face is cast
    /// ([CR 712.8d]): "If an ability of a double-faced card's front face allows it to be cast
    /// 'transformed' or 'converted,' that ability is also considered when evaluating that
    /// spell to determine if it can be cast." Its rendered text leaves the copy out.
    ///
    /// [CR 702.146a]: https://yawgatog.com/resources/magic-rules/#R702146a
    /// [CR 712.8d]: https://yawgatog.com/resources/magic-rules/#R7128d
    #[inline]
    pub const fn casts_disturbed(&self) -> bool {
        if !matches!(self.use_of_face, FaceUse::TransformingBack) {
            return false;
        }
        let mut i = 0;
        while i < self.casting.len() {
            if matches!(self.casting[i], CastingOption::Disturb(_)) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// Whether this face has disturb ([`crate::Filter::HasDisturb`]). A back face that is cast with
    /// its front's disturb lists the cost and doesn't have the ability
    /// ([`Face::casts_disturbed`]).
    pub fn has_disturb(&self) -> bool {
        !self.casts_disturbed()
            && (self.casting.iter()).any(|option| matches!(option, CastingOption::Disturb(_)))
    }

    /// Whether this face prints cascade ([`crate::Filter::HasCascade`]).
    pub fn has_cascade(&self) -> bool {
        self.abilities.iter().any(crate::Ability::is_cascade)
    }

    /// Whether this face has mutate ([`crate::Filter::HasMutate`]).
    pub fn has_mutate(&self) -> bool {
        (self.casting.iter()).any(|option| matches!(option, CastingOption::Mutate { .. }))
    }

    /// Whether this face has madness ([`crate::Filter::HasMadness`]).
    pub fn has_madness(&self) -> bool {
        (self.casting.iter()).any(|option| {
            matches!(
                option,
                CastingOption::Madness(_) | CastingOption::MadnessPaying { .. }
            )
        })
    }

    /// Whether this face has awaken ([`crate::Filter::HasAwaken`]).
    pub fn has_awaken(&self) -> bool {
        (self.casting.iter()).any(|option| matches!(option, CastingOption::Awaken { .. }))
    }

    /// Whether an ability of this face lets its card be cast from `zone` using its casting
    /// option of kind `option` ([`crate::Ability::cast_self_using`]), as Tenacious Underdog's
    /// "You may cast this card from your graveyard using its blitz ability."
    pub fn casts_self_using(&self, zone: crate::Zone, option: crate::cost::OptionKind) -> bool {
        self.abilities
            .iter()
            .any(|ability| ability.self_cast_using() == Some((zone, option)))
    }

    /// Whether this is the half of a split card with aftermath ([CR 702.127a]): "This half of
    /// this split card can't be cast from any zone other than a graveyard". It is cast only
    /// with its [`CastingOption::Aftermath`], which only a cast from a graveyard pays.
    ///
    /// [CR 702.127a]: https://yawgatog.com/resources/magic-rules/#R702127a
    #[inline]
    pub const fn is_aftermath_half(&self) -> bool {
        let mut i = 0;
        while i < self.casting.len() {
            if matches!(self.casting[i], CastingOption::Aftermath) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// Whether the face has a cost paid any number of times whose payments the spell counts
    /// as [`crate::PaidAmount::TimesKicked`]: multikicker ([`CastingOption::Multikicker`]), whose
    /// "for each time it was kicked" reads it, or squad ([`CastingOption::Squad`]).
    pub const fn multikicked(&self) -> bool {
        let mut i = 0;
        while i < self.casting.len() {
            if matches!(
                self.casting[i],
                CastingOption::Multikicker(_)
                    | CastingOption::Squad(_)
                    | CastingOption::SquadCost(_)
            ) {
                return true;
            }
            i += 1;
        }
        false
    }

    /// How many costs with no keyword the face lists that may be paid any number of times
    /// ([`CastingOption::Repeated`]).
    pub const fn repeated_costs(&self) -> u8 {
        let (mut costs, mut i) = (0, 0);
        while i < self.casting.len() {
            costs += matches!(self.casting[i], CastingOption::Repeated(_)) as u8;
            i += 1;
        }
        costs
    }

    /// Whether the spell counts how many times it was kicked, as [`crate::PaidAmount::TimesKicked`]:
    /// by a [`multikicked`](Face::multikicked) cost, or by the one or two kickers it lists
    /// ([`CastingOption::Kicker`]), each paid at most once
    /// ([CR 702.33d](https://yawgatog.com/resources/magic-rules/#R70233d)).
    pub const fn counts_kicks(&self) -> bool {
        let mut i = 0;
        while i < self.casting.len() {
            if matches!(self.casting[i], CastingOption::Kicker { .. }) {
                return true;
            }
            i += 1;
        }
        self.multikicked()
    }

    /// Applies the definition's generated shape to this face.
    #[must_use]
    pub const fn for_shape(self, shape: Shape, face: FaceIx) -> Self {
        Self {
            use_of_face: FaceUse::of(shape, face.0 == 0),
            has_adventure: matches!(shape, Shape::Adventure) && face.0 == 0,
            ..self
        }
    }

    /// Whether this is the combined back face of a meld pair ([`Shape::Melded`]).
    #[inline]
    pub const fn is_melded(&self) -> bool {
        matches!(self.use_of_face, FaceUse::Melded)
    }

    /// Whether casting or playing the card can normally choose this face. Timing, cost and
    /// whether it is a spell or a land are checked separately.
    #[inline]
    pub const fn playable(&self) -> bool {
        matches!(
            self.use_of_face,
            FaceUse::Playable | FaceUse::Prototype | FaceUse::Bestowed
        ) || self.casts_converted()
    }

    /// Whether the mana value of a permanent with this face up comes from the front faces of
    /// the cards that represent it, not from this face's mana cost: the back face of a
    /// transforming card ([CR 712.6d]) or a meld pair's combined back face ([CR 713.5c]).
    ///
    /// [CR 712.6d]: https://yawgatog.com/resources/magic-rules/#R7126d
    /// [CR 713.5c]: https://yawgatog.com/resources/magic-rules/#R7135c
    #[inline]
    pub const fn uses_front_mana_value(&self) -> bool {
        matches!(
            self.use_of_face,
            FaceUse::TransformingBack | FaceUse::Melded
        )
    }

    /// Whether this face's own static ability forbids mana payments when casting it.
    pub fn cant_spend_mana(&self) -> bool {
        self.abilities.iter().any(Ability::forbids_spending_mana)
    }

    /// Whether this face allows its owner to cast it while searching their own library.
    pub fn permits_cast_while_searching(&self) -> bool {
        self.abilities
            .iter()
            .any(Ability::permits_cast_while_searching)
    }

    /// Whether this face is an instant or a sorcery: its spell resolves by following its
    /// instructions, not by becoming a permanent
    /// ([CR 608.2](https://yawgatog.com/resources/magic-rules/#R6082),
    /// [CR 608.3](https://yawgatog.com/resources/magic-rules/#R6083)).
    pub fn is_instant_or_sorcery(&self) -> bool {
        self.types.intersects(Types::INSTANT.union(Types::SORCERY))
    }

    /// The spell ability of an instant or sorcery, or the targeting ability of an Aura
    /// spell: what the spell targets and does as it resolves. An ability that only a spell
    /// cast with one of its options has ([`CastingOption::ability`]) is not it. A bestowed
    /// face's is the enchant creature it gains ([`crate::BESTOW_ENCHANT`]).
    pub fn spell_ability(&self) -> Option<&'static Ability> {
        if self.casting.is_empty() {
            return self
                .abilities
                .iter()
                .find(|a| a.kind() == AbilityKind::Spell);
        }
        // A bestowed face lists the casting options of the face it is made of.
        if self.is_bestowed() {
            return Some(&crate::BESTOW_ENCHANT);
        }
        let optional = |index: usize| {
            self.casting
                .iter()
                .any(|o| o.ability().is_some_and(|a| a.index() == index))
        };
        (self.abilities.iter().enumerate())
            .find(|&(index, a)| a.kind() == AbilityKind::Spell && !optional(index))
            .map(|(_, a)| a)
    }

    /// The spell ability of this face cast with the options `costs`: its changed text when its
    /// overload or cleave cost is paid ([`CastingOption::Rewritten`]), its mutating one when its
    /// mutate cost is ([`CastingOption::Mutate`]), else [`Face::spell_ability`].
    pub fn spell_ability_with(&self, costs: Castings) -> Option<&'static Ability> {
        if !costs.is_empty()
            && let Some(ability) = self.casting_option_ability(costs)
        {
            return Some(ability);
        }
        self.spell_ability()
    }

    #[cold]
    #[inline(never)]
    fn casting_option_ability(&self, costs: Castings) -> Option<&'static Ability> {
        costs
            .listed(self)
            .find_map(|o| o.ability().map(|ability| &self.abilities[ability.index()]))
    }

    /// Whether a waterbend cost can be among the costs of casting this face (see CR 701.67a):
    /// its additional cost's ([`CostPart::spell_waterbend`]), or a casting option's part, as
    /// Ruinous Waterbending's "you may waterbend {4}".
    #[inline]
    pub fn waterbends(&self) -> bool {
        !(self.additional_cost.is_empty() && self.casting.is_empty()) && self.has_waterbend()
    }

    /// [`Self::waterbends`] for a face with an additional cost or a casting option, out of line
    /// because few faces have either.
    #[cold]
    #[inline(never)]
    fn has_waterbend(&self) -> bool {
        self.additional_cost
            .iter()
            .any(|part| part.spell_waterbend().is_some())
            || self
                .casting
                .iter()
                .any(|option| option.parts().iter().any(CostPart::is_waterbend))
    }

    /// The parts that are not mana of the cost of casting this face with the options
    /// `costs`, in the order printed: its additional cost, then those of each option paid
    /// ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f)): "The total cost is
    /// the mana cost or alternative cost (as determined in rule 601.2b), plus all additional
    /// costs and cost increases, and minus all cost reductions."
    ///
    /// An emerge cost's sacrifice and a harmonize cost's tap are left out. Their object is
    /// chosen before the total cost is found, since it reduces that cost, and it is moved or
    /// tapped apart from these parts ([CR 702.119c]): "You choose which permanent to sacrifice
    /// as you choose to pay a spell's emerge cost (see rule 601.2b), and you sacrifice that
    /// permanent as you pay the total cost (see rule 601.2h)." [CR 702.180b] says the same of
    /// harmonize's tap.
    ///
    /// [CR 702.119c]: https://yawgatog.com/resources/magic-rules/#R702119c
    /// [CR 702.180b]: https://yawgatog.com/resources/magic-rules/#R702180b
    /// `grants` are the keyword costs the game's rule changes give, one of which `costs` may
    /// pay ([`Castings::with_keyed`]).
    pub fn cost_parts<'a>(
        &'a self,
        costs: Castings,
        grants: &'a KeyedGrants,
    ) -> impl Iterator<Item = &'static CostPart> + use<'a> {
        OneAtATime(
            self.additional_cost.iter().chain(
                costs
                    .paid(self, grants)
                    .filter(|o| !matches!(o, CastingOption::Reduced { .. }))
                    .flat_map(CastingOption::parts),
            ),
        )
    }
}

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

impl Face {
    /// Whether any ability of the face reads the mana spent to cast it: the number of colors
    /// of mana spent ([`PaidAmount::ColorsSpent`], converge) or an {X} in its mana cost, so that
    /// casting it without paying could give a different result than paying.
    pub fn reads_mana_spent(&self) -> bool {
        let mut reads = self.cost.x > 0;
        for ability in self.abilities {
            ability.walk(&mut |node| {
                reads |= matches!(
                    node,
                    crate::Node::Amount(crate::Amount::Paid(crate::PaidAmount::ColorsSpent))
                );
            });
        }
        reads
    }

    /// A face with no cost, types or abilities: where a card file's face starts.
    pub const EMPTY: Face = Face {
        name: "",
        cost: ManaCost::NONE,
        has_mana_cost: false,
        supertypes: Supertypes::NONE,
        types: Types::NONE,
        subtypes: SubtypeWords::NONE,
        colors: Colors::NONE,
        power: None,
        toughness: None,
        loyalty: None,
        loyalty_x: false,
        defense: None,
        keywords: Keywords::NONE,
        abilities: &[],
        casting: &[],
        use_of_face: FaceUse::Playable,
        has_adventure: false,
        additional_cost: &[],
        cast_condition: None,
        cast_condition_of_flashback: false,
        cast_only_from: None,
        flash_if: None,
        grants: &[],
        excepts: &[],
        flavor_words: &[],
        wordings: &[],
        named_only: false,
        unprinted: false,
        anchors: &[],
    };

    /// One of this face's own abilities or of those it grants.
    pub fn ability(&'static self, ability: super::FaceAbility) -> &'static Ability {
        match ability {
            super::FaceAbility::Own(i) => &self.abilities[i.index()],
            super::FaceAbility::Grant(i) if i == crate::GRANTED_ENCORE_IX => {
                &crate::GRANTED_ENCORE_FOR_MANA_VALUE
            }
            super::FaceAbility::Grant(i) => &self.grants[i.index()],
        }
    }
}
