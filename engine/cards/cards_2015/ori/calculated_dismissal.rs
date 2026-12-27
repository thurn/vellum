// Generated from the card store by `just card header`: notes go below the end marker.
//! Calculated Dismissal {2}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {3}.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, scry 2.
//! (To scry 2, look at the top two cards of your library, then put any number of them on the bottom
//! and the rest on top in any order.)
// End of the generated card header.
// Provisional (unread 8f2614dacc0c, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalculatedDismissal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{3}")),
            if_then(
                Condition::Compare(
                    Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ),
                &scry(you(), 2),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();
