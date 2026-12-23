// Generated from the card store by `just card header`: notes go below the end marker.
//! Portent of Calamity {X}{U}
//! Sorcery
//!
//! Reveal the top X cards of your library. For each card type, you may exile a card of that type
//! from among them. Put the rest into your graveyard. You may cast a spell from among the exiled
//! cards without paying its mana cost if you exiled four or more cards this way. Then put the rest
//! of the exiled cards into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PortentOfCalamity
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Dig {
            player: you(),
            library: None,
            look: Amount::X,
            take: Taken::ExiledOneOfEachType,
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        },
        if_then(
            Condition::Compare(
                Amount::Count(&those()),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ),
            &may_cast_free(you(), those()),
        ),
        return_to_hand(exiled_with_this()),
    ]))])
    .card();
