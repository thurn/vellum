// Generated from the card store by `just card header`: notes go below the end marker.
//! Informed Inkwright {1}{W}
//! Creature — Human Wizard, 2/2
//!
//! Vigilance
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, create a 1/1
//! white and black Inkling creature token with flying.
// End of the generated card header.
// Provisional (unread 889ed680f21a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Informed Inkwright
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ])
    },
);
static INKLING: CardDef = Token::InklingTokenWb11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::InformedInkwright
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &INKLING, 1))])
    .flavor_words(&[FlavorWord::new(0, "Repartee")])
    .card()
    .creating(&[&INKLING]);
