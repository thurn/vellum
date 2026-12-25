// Generated from the card store by `just card header`: notes go below the end marker.
//! Saheeli's Directive {X}{R}{R}{R}
//! Sorcery
//!
//! Improvise (Each artifact you tap after you're done activating mana abilities pays for {1}.)
//! Reveal the top X cards of your library. You may put any number of artifact cards with mana value
//! X or less from among them onto the battlefield. Then put all cards revealed this way that
//! weren't put onto the battlefield into your graveyard.
// End of the generated card header.
// Provisional (unread c21defac554b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaheelisDirective
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::StopThen])
        .effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::X,
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: true,
                filter: Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most_x()]),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        })])
    .card();
