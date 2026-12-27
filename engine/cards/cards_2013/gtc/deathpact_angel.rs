// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathpact Angel {3}{W}{B}{B}
//! Creature — Angel, 5/5
//!
//! Flying
//! When this creature dies, create a 1/1 white and black Cleric creature token. It has
//! "{3}{W}{B}{B}, {T}, Sacrifice this token: Return a card named Deathpact Angel from your
//! graveyard to the battlefield."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Deathpact Angel
static CLERIC: CardDef = Token::ClericTokenWb
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{W}{B}{B}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&sequence(&[
        choose(
            you(),
            cards_in(Zone::Graveyard, &you(), Filter::Named("Deathpact Angel")),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        return_to_battlefield(those()),
    ]))])
    .card();

pub static CARD: CardDef = Printed::DeathpactAngel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &CLERIC, 1))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card()
    .creating(&[&CLERIC]);
