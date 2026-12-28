//! What [`Amount::Distinct`](super::Amount::Distinct) counts the different values of.

/// A quality of an object whose different values [`Amount::Distinct`](super::Amount::Distinct)
/// counts, each value once however many of the objects have it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Quality {
    /// Card types ([CR 300.1]): "The card types are artifact, battle, conspiracy, creature,
    /// dungeon, enchantment, instant, kindred, land, phenomenon, plane, planeswalker, scheme,
    /// sorcery, and vanguard." Token permanents contribute their types on the battlefield.
    /// A token in a graveyard is not a card, so it contributes nothing there.
    ///
    /// [CR 300.1]: https://yawgatog.com/resources/magic-rules/#R3001
    CardType,
    /// Permanent types ([CR 110.4]): "There are six permanent types: artifact, battle,
    /// creature, enchantment, land, and planeswalker." The card types of [`Quality::CardType`]
    /// cut to these, so an instant, sorcery or kindred type counts for nothing.
    ///
    /// [CR 110.4]: https://yawgatog.com/resources/magic-rules/#R1104
    PermanentType,
    /// Basic land types ([CR 305.6]): "The basic land types are Plains, Island, Swamp,
    /// Mountain, and Forest. If an object uses the words 'basic land type,' it's referring to
    /// one of these subtypes." Read from the objects' current subtypes, so a Dryad Arbor counts
    /// Forest and a land that is both an Island and a Swamp counts two. Domain (an ability
    /// word) reads it: Tribal Flames, Territorial Kavu.
    ///
    /// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
    BasicLandType,
    /// Creature types ([CR 205.3m]): "Creatures and kindreds share their lists of subtypes;
    /// these subtypes are called creature types." A changeling has every one. Targets "that
    /// share a creature type" compare it ([`crate::TargetSpec::sharing`]).
    ///
    /// [CR 205.3m]: https://yawgatog.com/resources/magic-rules/#R2053m
    CreatureType,
    /// Colors: white, blue, black, red and green, as "the number of colors among permanents
    /// you control" (Bloom Hulk-style counts, Moonveil Regent). Colorless is no color.
    Color,
    /// Power: coven's "creatures with different powers", as Augur of Autumn reads it.
    Power,
    /// Names: Field of the Dead's "lands with different names". An object with no name (a
    /// face-down permanent) has none to count.
    Name,
    /// Kinds of counters on permanents: Hundred-Battle Veteran's "different kinds of counters
    /// among creatures you control". A kind on several of them counts once
    /// ([CR 122.1]): "Counters with the same name or description are interchangeable."
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    CounterKind,
    /// Controllers: "two target creatures controlled by different players"
    /// ([`crate::TargetSpec::different`]). One value for each permanent.
    Controller,
    /// Mana values: "for each different mana value among nonland permanents you control"
    /// (Lunar Insight). [CR 202.3]: "The mana value of an object is a number equal to the total
    /// amount of mana in its mana cost, regardless of color." [CR 202.3a]: "The mana value of
    /// an object with no mana cost is 0, unless that object is the back face of a nonmodal
    /// double-faced permanent or spell, or it is a melded permanent." So tokens with no cost
    /// share the value 0.
    ///
    /// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
    /// [CR 202.3a]: https://yawgatog.com/resources/magic-rules/#R2023a
    ManaValue,
    /// Color pairs: Niv-Mizzet, Guildpact's "the number of different color pairs among
    /// permanents you control that are exactly two colors". The value of an object of exactly
    /// two colors is those two; an object of any other number of colors has none to count
    /// ([CR 105.5]): "If an effect refers to a color pair, it means exactly two of the five
    /// colors." There are ten.
    ///
    /// [CR 105.5]: https://yawgatog.com/resources/magic-rules/#R1055
    ColorPair,
    /// Mana costs ([CR 202.1]): "A card's mana cost is indicated by mana symbols near the top of
    /// the card." Two costs differ when their symbols do, so {2}{B} and {1}{B}{B} are two
    /// though both have mana value 3, and an object with no mana cost, such as a land, has none
    /// to count. A split card has the combined cost of its halves. Embodiment of Agonies.
    ///
    /// [CR 202.1]: https://yawgatog.com/resources/magic-rules/#R2021
    ManaCost,
    /// Planeswalker types ([CR 205.3j]): "Planeswalkers have their own unique set of subtypes; these
    /// subtypes are called planeswalker types." Tam, the Possibility's "the number of
    /// planeswalker types among planeswalkers you control". A type that several of them have
    /// counts once.
    ///
    /// [CR 205.3j]: https://yawgatog.com/resources/magic-rules/#R2053j
    PlaneswalkerType,
}

impl Quality {
    /// One value of it: "creature type".
    pub const fn singular(self) -> &'static str {
        match self {
            Quality::CardType => "card type",
            Quality::PermanentType => "permanent type",
            Quality::BasicLandType => "basic land type",
            Quality::CreatureType => "creature type",
            Quality::Color => "color",
            Quality::Power => "power",
            Quality::Name => "name",
            Quality::CounterKind => "kind of counter",
            Quality::Controller => "controller",
            Quality::ColorPair => "color pair",
            Quality::ManaValue => "mana value",
            Quality::ManaCost => "mana cost",
            Quality::PlaneswalkerType => "planeswalker type",
        }
    }
}
