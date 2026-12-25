// Generated from the card store by `just card header`: notes go below the end marker.
//! Sundering Eruption {2}{R}
//! Sorcery
//!
//! Destroy target land. Its controller may search their library for a basic land card, put it onto
//! the battlefield tapped, then shuffle. Creatures without flying can't block this turn.
//!
//! Volcanic Fissure
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

/// "Creatures without flying can't block this turn."
const GROUNDED_CANT_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(permanents(Filter::All(&[
        creature(),
        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
    ]))),
    when: When::Never,
};

pub static CARD: CardDef = card_with_shape(
    Card::SunderingEruption,
    PrintedShape::SunderingEruption,
    &[
        Printed::SunderingEruption.abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(land()))
            .effect(&sequence(&[
                destroy(target()),
                may(
                    its_controller(),
                    &search(its_controller(), BASIC_LAND, Found::OntoBattlefieldTapped),
                ),
                change_rule(&GROUNDED_CANT_BLOCK, Duration::EndOfTurn),
            ]))]),
        Printed::VolcanicFissure.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);
