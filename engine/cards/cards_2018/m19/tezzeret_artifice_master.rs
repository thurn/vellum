// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret, Artifice Master {3}{U}{U}
//! Legendary Planeswalker — Tezzeret, loyalty 5
//!
//! +1: Create a 1/1 colorless Thopter artifact creature token with flying.
//! 0: Draw a card. If you control three or more artifacts, draw two cards instead.
//! −9: You get an emblem with "At the beginning of your end step, search your library for a
//! permanent card, put it onto the battlefield, then shuffle."
// End of the generated card header.
// Provisional (unread 6527340af8aa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tezzeret, Artifice Master
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();
pub static EMBLEM: CardDef = card(
    "Tezzeret, Artifice Master Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&search(
            you(),
            Filter::Types(Types::PERMANENT),
            Found::OntoBattlefield,
        )),
    ])],
);

pub static CARD: CardDef = Printed::TezzeretArtificeMaster
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &THOPTER, 1)),
        Ability::activated(Cost::loyalty(0)).effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
            &draw(you(), 2),
            &draw(you(), 1),
        )),
        Ability::activated(Cost::loyalty(-9)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::instead_if(1, "")])
    .card()
    .creating(&[&THOPTER, &EMBLEM]);
