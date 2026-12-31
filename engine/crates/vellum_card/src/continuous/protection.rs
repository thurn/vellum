//! Protection: what a permanent can have protection from ([`Protection`]).

use crate::characteristics::Colors;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::words::ColorWords;

/// What a permanent has protection from: the quality of [CR 702.16a], "usually a color (as in
/// “protection from black”) but can be any characteristic value or information."
///
/// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Protection {
    /// From each of these colors, as "protection from red" ([CR 702.16g]): "“Protection from
    /// [quality A] and from [quality B]” is shorthand for “protection from [quality A]” and
    /// “protection from [quality B]”".
    ///
    /// [CR 702.16g]: https://yawgatog.com/resources/magic-rules/#R70216g
    ColorWords(ColorWords),
    /// From the color the controller of the resolving spell or ability chooses as the effect
    /// begins, "protection from the color of your choice" ([CR 105.4]): "If a player is asked
    /// to choose a color, they must choose one of the five colors." In a static ability it is
    /// "protection from the chosen color", the color chosen as its permanent entered
    /// ([`crate::Modification::Chosen`] reads the same color).
    ///
    /// [CR 105.4]: https://yawgatog.com/resources/magic-rules/#R1054
    ChosenColor,
    /// From sources with the card name chosen as the permanent entered ([CR 702.16a]):
    /// "If the quality happens to be a card name, it is treated as such only if the protection
    /// ability specifies that the quality is a name."
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    ChosenName,
    /// "Protection from colorless or from the color of your choice", as Angelic Intervention gives:
    /// as the effect begins, the controller of the resolving spell or ability chooses colorless
    /// or one of the five colors ([`crate::Purpose::ColorOrColorless`]). Colorless is no color
    /// ([CR 105.4]): "“Multicolored” is not a color. Neither is “colorless.”" No static ability
    /// has it.
    ///
    /// [CR 105.4]: https://yawgatog.com/resources/magic-rules/#R1054
    ColorlessOrChosenColor,
    /// "Protection from artifacts or from the color of your choice", as Apostle's Blessing gives:
    /// as the effect begins, the controller of the resolving spell or ability chooses artifacts
    /// or one of the five colors ([`crate::Purpose::ArtifactOrColor`]). Artifacts is a card type
    /// ([CR 702.16a]): "If the quality is a card type, subtype, or supertype, the ability applies
    /// to sources that are permanents with that card type, subtype, or supertype". No static
    /// ability has it.
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    ArtifactOrChosenColor,
    /// From each source the filter accepts, whose parts are those of
    /// [`Filter::is_source_quality`]: "protection from creatures" (Beloved Chaplain), "from
    /// Goblins" (Warren-Scourge Elf), "from multicolored" (Stonecoil Serpent), "from mana value 3
    /// or greater" (Mistmeadow Skulk), and "from everything", which is [`Filter::Any`]
    /// (Progenitus). A card type, subtype or supertype applies to permanents and to sources
    /// elsewhere ([CR 702.16a]): "If the quality is a card type, subtype, or supertype, the
    /// ability applies to sources that are permanents with that card type, subtype, or supertype
    /// and to any sources not on the battlefield that are of that card type, subtype, or
    /// supertype."
    ///
    /// [`Filter::InZone`] of the stack is "spells" (Emrakul, the World Anew): any spell on the
    /// stack, its controller's own among them, and neither the permanent a spell became nor an
    /// ability on the stack. Of the battlefield it is "permanents", as in "from noncreature
    /// permanents": neither a spell nor a card in another zone whose ability it is.
    ///
    /// [`Filter::Whose`] is protection from players, "from each of your opponents" (Cliffside
    /// Rescuer) or "from the chosen player" (True-Name Nemesis), and accepts what those players
    /// control ([CR 702.16k]): "A permanent or player with protection from a specific player has
    /// protection from each object that player controls and protection from each object that
    /// player owns not controlled by another player, regardless of that object’s characteristic
    /// values." For a resolving effect "your" is its controller, for as long as it lasts.
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    /// [CR 702.16k]: https://yawgatog.com/resources/magic-rules/#R70216k
    From(&'static Filter),
    /// From "permanents that were cast this turn", as Emrakul, the World Anew says: a permanent
    /// that was a spell and entered the battlefield this turn. One put onto the battlefield
    /// or created as a token was not cast, and one that left and came back is a new object
    /// ([CR 400.7]) that was not cast.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    PermanentsCastThisTurn,
    /// From each color that one of these objects has ([CR 702.16i]): "“Protection from each [set
    /// of characteristics, qualities, or players]” is shorthand for “protection from [A],”
    /// “protection from [B],” and so on for each characteristic, quality, or player in the set."
    /// A static ability reads the colors as they are, as Empty-Shrine Kannushi's "protection from
    /// each color among permanents you control" does. In a static ability, [`Objects::Those`] is each
    /// permanent it gives the protection to, read by itself: Earnest Fellowship's "each creature has
    /// protection from each of its colors", which gives a colorless creature none. A resolving effect settles them as it
    /// begins, as Samite Elder's "protection from each of that permanent's colors" does.
    ///
    /// [CR 702.16i]: https://yawgatog.com/resources/magic-rules/#R70216i
    ColorsOf(&'static Objects),
    /// From each card type that one of these objects has, as [`Protection::ColorsOf`] is from each
    /// color: "protection from each of the exiled card's card types" (Mirror Golem), of the cards
    /// exiled with the permanent whose static ability this is ([`Objects::ExiledWithThis`]). An
    /// artifact creature card gives protection from artifacts and from creatures. With no card
    /// exiled it is from nothing.
    CardTypesOf(&'static Objects),
    /// "Protection from each mana value among these objects", as Rebbec, Architect of
    /// Ascension gives: each mana value that one of the objects has, read continuously
    /// ([CR 611.3a]), so one that leaves takes its value with it. A token without a mana cost
    /// has mana value 0, and a spell on the stack counts its X.
    ///
    /// [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
    ManaValuesOf(&'static Objects),
    /// What the first says, by a static ability that says "this effect doesn't remove" the Auras
    /// of the second, as Pledge of Loyalty and Spectra Ward do ([CR 702.16n]): "This means that
    /// the specified Auras aren’t put into their owners’ graveyards as a state-based action. If
    /// the creature has other instances of protection from the same quality, those instances
    /// affect Auras as normal."
    ///
    /// [CR 702.16n]: https://yawgatog.com/resources/magic-rules/#R70216n
    Sparing(&'static Protection, SparedAuras),
    /// "Target creature gains protection from the chosen color", of a resolving ability: the
    /// color the ability's source chose as it entered, read as it last was once the source has
    /// left ([CR 608.2h]). No color is chosen anew. Floating Shield.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    SourceChosenColor,
    /// "Protection from each color that's not in your commander's color identity": every color
    /// outside the union of the controller's commanders' identities, read as the layers apply
    /// ([CR 903.4]). A colorless identity gives all five colors. A player with no commander has
    /// no identity, so this gives nothing ([CR 903.4f]): "That part of the ability won't do
    /// anything." Commander's Plate.
    ///
    /// [CR 903.4]: https://yawgatog.com/resources/magic-rules/#R9034
    /// [CR 903.4f]: https://yawgatog.com/resources/magic-rules/#R9034f
    OutsideCommanderIdentity,
}

/// The Auras that an effect that gives protection doesn't remove ([`Protection::Sparing`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SparedAuras {
    /// "This effect doesn't remove this Aura", as White Ward says.
    This,
    /// "This effect doesn't remove Auras", as Spectra Ward says.
    All,
    /// "This effect doesn't remove Auras and Equipment you control that are already attached"
    /// ([CR 702.16n]), where "you" is the controller of the Aura that gives the protection. An
    /// opponent's Aura falls off, and one attached later is refused. Benevolent Blessing.
    ///
    /// [CR 702.16n]: https://yawgatog.com/resources/magic-rules/#R70216n
    Yours,
}

impl Protection {
    /// Everything, as Progenitus says ([CR 702.16j]): "Such a permanent or player can’t be
    /// targeted by spells or abilities and can’t be enchanted by Auras. Such a permanent can’t
    /// be equipped by Equipment, fortified by Fortifications, or blocked by creatures. All
    /// damage that would be dealt to such a permanent or player is prevented." A player's is
    /// [`crate::PlayerRules::PROTECTION_FROM_EVERYTHING`].
    ///
    /// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
    pub const EVERYTHING: Protection = Protection::From(&Filter::Any);

    /// "Protection from colorless", from each source with no color.
    pub const COLORLESS: Protection = Protection::From(&Filter::Colorless);

    /// "Protection from multicolored", as Stonecoil Serpent says.
    pub const MULTICOLORED: Protection = Protection::From(&Filter::Multicolored);

    /// "Protection from monocolored", as Guardian of the Guildpact says ([CR 105.2a]): "A
    /// monocolored object is exactly one of the five colors."
    ///
    /// [CR 105.2a]: https://yawgatog.com/resources/magic-rules/#R1052a
    pub const MONOCOLORED: Protection = Protection::From(&Filter::All(&[
        Filter::Colored,
        Filter::Not(&Filter::Multicolored),
    ]));

    /// "Protection from each of your opponents", as Cliffside Rescuer says.
    pub const YOUR_OPPONENTS: Protection = Protection::From(&Filter::Whose(&Players::EachOpponent));

    /// "Protection from the chosen player", as True-Name Nemesis says.
    pub const CHOSEN_PLAYER: Protection = Protection::From(&Filter::Whose(&Players::Chosen));

    /// "Protection from that player", the first target ([CR 702.16k]), of a resolving effect: from
    /// each object the player controls, and each they own that nobody controls. The effect keeps
    /// which player it is ([`Protection::targeted_player`]).
    ///
    /// [CR 702.16k]: https://yawgatog.com/resources/magic-rules/#R70216k
    pub const TARGET_PLAYER: Protection =
        Protection::From(&Filter::Whose(&Players::Target(crate::SpecIx::new(0))));

    /// "Protection from that player", the one whom an instruction carried out for each player is about
    /// ([`crate::Effect::ForEachPlayer`]): "For each opponent who does, you gain protection from that
    /// player". The effect keeps which player it is, as [`Protection::TARGET_PLAYER`] does.
    pub const THAT_PLAYER: Protection = Protection::From(&Filter::Whose(&Players::ThatPlayer));

    /// The one player that this is protection from, as "that player" of a resolving effect: whom it
    /// targeted, or whom [`Protection::THAT_PLAYER`] names.
    pub const fn targeted_player(&self) -> Option<&'static Players> {
        if let Protection::From(Filter::Whose(
            players @ (Players::Target(_) | Players::ThatPlayer),
        )) = *self
        {
            Some(players)
        } else {
            None
        }
    }

    /// The one player that a resolving effect which gives this settles as it begins:
    /// [`Protection::targeted_player`], or the source's chosen player
    /// ([`Protection::CHOSEN_PLAYER`]), who is not the one an affected permanent chose.
    pub const fn settled_player(&self) -> Option<&'static Players> {
        if let Protection::From(Filter::Whose(players @ Players::Chosen)) = *self {
            Some(players)
        } else {
            self.targeted_player()
        }
    }

    /// [`Protection::ColorWords`], as a card file writes it.
    #[allow(non_snake_case)]
    pub const fn Colors(colors: Colors) -> Protection {
        Protection::ColorWords(ColorWords::new(colors))
    }

    /// Whether what it is from can change while the permanent has it: a value its permanent chose,
    /// or the colors or card types of objects. Oracle text says such a protection in a sentence, "this creature
    /// has protection from the chosen color", and any other as a keyword.
    pub const fn is_read_from_the_game(&self) -> bool {
        match self {
            Protection::ChosenColor
            | Protection::ChosenName
            | Protection::ColorlessOrChosenColor
            | Protection::ArtifactOrChosenColor
            | Protection::CardTypesOf(_)
            | Protection::ManaValuesOf(_)
            | Protection::ColorsOf(_)
            | Protection::SourceChosenColor
            | Protection::OutsideCommanderIdentity => true,
            Protection::From(filter) => filter.reads_chosen(),
            Protection::Sparing(from, _) => from.is_read_from_the_game(),
            Protection::ColorWords(_) | Protection::PermanentsCastThisTurn => false,
        }
    }

    /// The protection without the Auras its effect doesn't remove, and those.
    pub const fn sparing(self) -> (Protection, Option<SparedAuras>) {
        match self {
            Protection::Sparing(from, spared) => (*from, Some(spared)),
            Protection::ColorWords(_)
            | Protection::ChosenColor
            | Protection::ChosenName
            | Protection::ColorlessOrChosenColor
            | Protection::ArtifactOrChosenColor
            | Protection::From(_)
            | Protection::PermanentsCastThisTurn
            | Protection::CardTypesOf(_)
            | Protection::ManaValuesOf(_)
            | Protection::ColorsOf(_)
            | Protection::SourceChosenColor
            | Protection::OutsideCommanderIdentity => (self, None),
        }
    }
}
