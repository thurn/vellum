//! The wordings of a chosen value: what a player chooses ("choose a player", "choose a
//! basic land type") and the value an ability reads back ("the chosen player").

use crate::ChosenKind;

/// The player a permanent chose as it entered, or a resolution chose
/// ([`crate::Players::Chosen`]).
pub(super) const PLAYER: &str = "the chosen player";

/// "As this creature enters, choose a player": `this` chooses a value of `kind` as it enters.
pub(super) fn as_enters(this: &str, kind: ChosenKind) -> String {
    format!("as {this} enters, choose {}", self::kind(kind))
}

/// What a player chooses a value of `kind` as: "a color", "a card name", "an opponent".
pub(super) const fn kind(kind: ChosenKind) -> &'static str {
    match kind {
        ChosenKind::Color => "a color",
        ChosenKind::CreatureType => "a creature type",
        ChosenKind::CardName => "a card name",
        ChosenKind::Word => "a color word or a basic land type",
        ChosenKind::Player => "a player",
        ChosenKind::Opponent => "an opponent",
        ChosenKind::BasicLandType => "a basic land type",
        ChosenKind::CardType => "a card type",
    }
}

/// What [`crate::Filter::Chosen`] of `kind` says after its noun: "creature spell of the chosen
/// type", "card of the chosen type", "creatures you control of the chosen color", and "all
/// cards with that name", as Cabal Therapy says of the name it chose. Oracle text says "type"
/// for a creature type, a basic land type and a card type alike.
pub(super) const fn filter(kind: ChosenKind) -> &'static str {
    match kind {
        ChosenKind::Color => "of the chosen color",
        ChosenKind::CreatureType | ChosenKind::BasicLandType | ChosenKind::CardType => {
            "of the chosen type"
        }
        ChosenKind::CardName => "with that name",
        // `check` refuses a filter of these: a chosen player is `Filter::Whose`.
        ChosenKind::Player | ChosenKind::Opponent => "of the chosen player",
        ChosenKind::Word => "with the chosen word",
    }
}
