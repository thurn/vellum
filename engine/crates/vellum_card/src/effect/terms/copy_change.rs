//! What a copy exception changes ([`CopyChange`]).

use crate::CounterKind;
use crate::characteristics::{Subtype, Supertypes, Types};
use crate::index::{ExceptIx, GrantIx};
use crate::words::ColorWords;

/// One change a [`CopyException`](super::CopyException) makes to the values a copy takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CopyChange {
    /// "Except it's [power]/[toughness]" (CR 707.9b).
    PowerToughness(i8, i8),
    /// "Except ... its power and toughness are equal to this creature's power and toughness"
    /// ([CR 707.9b]): the copy has the power and toughness printed on the face that enters as
    /// the copy, 3/3 for a spell cast prototyped and 7/7 otherwise (Hulking Metamorph). The face
    /// is kept with the exception, so a copy of the copy has them too.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    SourcePowerToughness,
    /// Set the copy’s base power and toughness to half the last values, rounded up separately.
    HalfLastPowerToughnessUp,
    /// Use the selected group's summed power and toughness as copiable values: "except its power is
    /// equal to the total power of those creatures". The group is what
    /// [`ChoiceEffect::ChooseOneForEachPlayer`](crate::ChoiceEffect::ChooseOneForEachPlayer) chose
    /// earlier in the same effect, and its numbers are those it had as it was chosen. They are part
    /// of the copiable values of the copy (see [CR 707.9b]). Benthic Anomaly.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    GroupPowerToughness,
    /// "Except that the copy is [colors]", as Fork's copy is red (CR 707.9b): the copy's
    /// colors are these, whatever its mana cost says. They are color words of the copier's
    /// text, which a text-changing effect on the spell or ability that makes the copy
    /// changes ([CR 612.1]): Fork whose "red" reads "blue" makes a blue copy.
    ///
    /// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
    Colors(ColorWords),
    /// "Except it's [colors] in addition to its other colors" (CR 707.9b): the copy has these
    /// colors as well as the original's. The Jolly Balloon Man.
    AddColors(ColorWords),
    /// "Except it doesn't copy that creature's color" ([CR 707.9c]): "Some copy effects specifically
    /// state that they don't copy certain characteristics and the affected objects instead retain
    /// their original values." The copy has the copiable colors of the permanent that becomes the
    /// copy, or that enters as one. They are part of its copiable values, so a copy of the copy has
    /// the first copier's color. Only a permanent becoming or entering as a copy says it. Vesuvan
    /// Doppelganger.
    ///
    /// [CR 707.9c]: https://yawgatog.com/resources/magic-rules/#R7079c
    KeepColors,
    /// "Except it's a [subtype] in addition to its other types" (CR 707.9b).
    AddSubtype(Subtype),
    /// "Except it's an artifact in addition to its other types" ([CR 707.9b]): the copy has these
    /// card types as well as the original's. "The final set of values for that characteristic
    /// becomes part of the copiable values of the copy", so a copy of the copy has them too.
    /// Saheeli, the Sun's Brilliance.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    AddCardTypes(Types),
    /// "Except it's [card types] ... and it loses all other card types" ([CR 205.1a]): "the new
    /// card type(s) replaces any existing card types." The copy keeps the original's supertypes,
    /// and only those of its subtypes that correlate with the new card types: "If an object’s card
    /// type is removed, the subtypes correlated with that card type will remain if they are also
    /// the subtypes of a card type the object currently has; otherwise, they are also removed". A
    /// change that sets or adds a subtype comes after this one. Shelob, Child of Ungoliant.
    ///
    /// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
    SetCardTypes(Types),
    /// "Except it's a [creature type]", its only creature type, or "it's a Food artifact", its
    /// only artifact type ([CR 205.1a]): "the new subtype(s) replaces any existing subtypes from
    /// the appropriate set". Ardyn, the Usurper.
    ///
    /// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
    CreatureType(Subtype),
    /// "Except it's a [subtype]", where the copy keeps no other subtype of any card type, as
    /// the ruling on The Eleventh Hour says of its Alien: the token loses any non-Alien
    /// subtypes it has, such as Human or Vehicle. [`CopyChange::CreatureType`] replaces
    /// creature types only ([CR 205.1a]).
    ///
    /// [CR 205.1a]: https://yawgatog.com/resources/magic-rules/#R2051a
    OnlySubtype(Subtype),
    /// "Except its name is [name]" ([CR 707.9b]): "Some copy effects modify a characteristic as
    /// part of the copying process. The final set of values for that characteristic becomes
    /// part of the copiable values of the copy." So the legend rule reads this name, and a
    /// copy of the copy has it too. Chameleon, Master of Disguise and Superior Spider-Man.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    Name(&'static str),
    /// "Except it isn't legendary if the spell is legendary", as Double Major's copy is made
    /// (CR 707.9b): the copy has none of these supertypes, whether or not the original had
    /// them, so only the legendary spell's copy is changed.
    WithoutSupertypes(Supertypes),
    /// "Except it's legendary" ([CR 707.9b]): the copy has these supertypes as well as the
    /// original's. They are part of the copy's copiable values, so the legend rule reads them,
    /// and a copy of the copy has them too. Adagia, Windswept Bastion.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    WithSupertypes(Supertypes),
    /// "Except it has [the ability at this index of the face's grants]"
    /// ([CR 707.9a](https://yawgatog.com/resources/magic-rules/#R7079a)): "Some copy effects
    /// cause the copy to gain an ability as part of the copying process. This ability becomes
    /// part of the copiable values for the copy, along with any other abilities that were
    /// copied." The face that lists the exception lists the ability in
    /// [`crate::Face::grants`].
    Has(GrantIx),
    /// "And loses soulbond" ([CR 707.9a]): the copy has neither of the two triggered abilities
    /// that soulbond is (see CR 702.95a), and a copy of the copy has neither either. Mirage
    /// Phalanx.
    ///
    /// [CR 707.9a]: https://yawgatog.com/resources/magic-rules/#R7079a
    WithoutSoulbond,
    /// "Except it has [keywords]", such as haste. These abilities are copiable (CR 707.9a).
    AddKeywords(crate::Keywords),
    /// "Except it has no mana cost", as embalm's and eternalize's tokens are made
    /// ([CR 702.128a](https://yawgatog.com/resources/magic-rules/#R702128a)): "Create a token
    /// that's a copy of this card, except it's white, it has no mana cost, and it's a Zombie in
    /// addition to its other types."
    WithoutManaCost,
    /// The copy has this starting loyalty as a copiable value.
    StartingLoyalty(u8),
    /// "The copy ... has starting loyalty X", where X is the power of the creature sacrificed for
    /// casualty X ([`crate::CastingOption::CasualtyX`]), the one ability whose copy may say it
    /// ([CR 707.9b]): "The final set of values for that characteristic becomes part of the copiable
    /// values of the copy." The number is settled as the copy is made. The spell keeps it as its X
    /// and the token it becomes remembers it, so a copy of either has the same starting loyalty. Ob
    /// Nixilis, the Adversary.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    StartingLoyaltyOfSacrificed,
    /// "If it's a creature, it enters with [count] additional [counter] counters on it and has
    /// [abilities]": the exception at `except` of the face's list, which says the abilities,
    /// applies only if the permanent entering as the copy would be a creature, and then it also
    /// enters with the counters. What it would be is read as it would exist on the battlefield
    /// ([CR 614.12]), not from the permanent copied. The abilities are copiable values; the
    /// counters are not ([CR 707.9e]). Only a permanent entering as a copy
    /// ([`crate::Rewrite::EnterAsCopy`]) reads it. Moritte of the Frost.
    ///
    /// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
    /// [CR 707.9e]: https://yawgatog.com/resources/magic-rules/#R7079e
    IfCreature {
        except: ExceptIx,
        counter: CounterKind,
        count: u8,
    },
    /// "If [it] isn't a creature, it becomes [a creature] in addition to its other types": the
    /// exception at this index of the face's list, which says what it becomes, applies only if
    /// the copy isn't a creature by its copiable values with the exceptions before it, and is
    /// then a copiable value too ([CR 707.9b]): "The final set of values for that
    /// characteristic becomes part of the copiable values of the copy." Ultron, Artificial
    /// Malevolence.
    ///
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    IfNotCreature(ExceptIx),
}
