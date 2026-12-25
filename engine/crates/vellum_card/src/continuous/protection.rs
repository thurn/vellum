//! Protection: what a permanent can have protection from ([`Protection`], [`SourceClass`]).

use crate::characteristics::{Colors, Subtype};
use crate::words::ColorWords;

/// What a permanent has protection from: the quality of [CR 702.16a], "usually a color (as in
/// “protection from black”) but can be any characteristic value or information." Colors and
/// a few classes of source ([`SourceClass`]), everything among them, are the qualities the engine
/// has; a player would be a variant here.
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
    /// From each source of a class, as "protection from creatures" or "protection from spells
    /// that are one or more colors". An effect may give a permanent protection from creatures,
    /// instants, artifacts or sorceries. The engine reads the other classes only on the face of
    /// the permanent that prints them: the card table refuses an effect that gives one to
    /// anything else.
    From(SourceClass),
}

/// A class of source a permanent can have protection from ([`Protection::From`]). A card type
/// applies to permanents of that type and to sources of that type elsewhere ([CR 702.16a]):
/// "If the quality is a card type, subtype, or supertype, the ability applies to sources that
/// are permanents with that card type, subtype, or supertype and to any sources not on the
/// battlefield that are of that card type, subtype, or supertype."
///
/// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SourceClass {
    /// "Spells that are one or more colors": a spell on the stack with a color, as Emrakul,
    /// the Aeons Torn says. A colored permanent, and its abilities, are no such source.
    ColoredSpells,
    /// "Spells", as Emrakul, the World Anew says: any spell on the stack, colorless ones,
    /// copies and its controller's own among them. A permanent that a spell became, and an
    /// ability on the stack, are no such source.
    Spells,
    /// "Permanents that were cast this turn", as Emrakul, the World Anew says: a permanent
    /// that was a spell and entered the battlefield this turn. One put onto the battlefield
    /// or created as a token was not cast, and one that left and came back is a new object
    /// ([CR 400.7]) that was not cast.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    PermanentsCastThisTurn,
    /// "Creatures", as Beloved Chaplain says.
    Creatures,
    /// "Instants", as Emrakul, the Promised End says.
    Instants,
    /// "Artifacts", as Tel-Jilad Chosen says.
    Artifacts,
    /// "Sorceries", as Sword of Wealth and Power says.
    Sorceries,
    /// A subtype, written in the plural: "protection from Goblins" (Warren-Scourge Elf),
    /// "protection from Humans" (Yawgmoth, Thran Physician), "protection from Vampires"
    /// (Midnight Duelist), and "protection from Demons and from Dragons" (Baneslayer Angel).
    /// Only permanents and cards can have a creature type. A player has none, and a source
    /// with changeling has every creature type.
    Subtype(Subtype),
    /// "Everything", as Progenitus says ([CR 702.16j]): "Such a permanent or player can’t be
    /// targeted by spells or abilities and can’t be enchanted by Auras. Such a permanent can’t
    /// be equipped by Equipment, fortified by Fortifications, or blocked by creatures. All
    /// damage that would be dealt to such a permanent or player is prevented." A player's is
    /// [`crate::PlayerRules::PROTECTION_FROM_EVERYTHING`].
    ///
    /// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
    Everything,
}

impl Protection {
    /// [`Protection::ColorWords`], as a card file writes it.
    #[allow(non_snake_case)]
    pub const fn Colors(colors: Colors) -> Protection {
        Protection::ColorWords(ColorWords::new(colors))
    }
}
