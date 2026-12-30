// Generated from the card store by `just card header`: notes go below the end marker.
//! Ethereal Valkyrie {4}{W}{U}
//! Creature — Spirit Angel, 4/4
//!
//! Flying
//! Whenever this creature enters or attacks, draw a card, then exile a card from your hand face
//! down. It becomes foretold. Its foretell cost is its mana cost reduced by {2}. (On a later turn,
//! you may cast it for its foretell cost, even if this creature has left the battlefield.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::EtherealValkyrie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS).effect(&sequence(&[
        draw(you(), 1),
        choose(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Exile, Place::None),
        ),
        Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDown(
            those(),
        ))),
        become_foretold_for_less(you(), those()),
    ]))])
    .card();
