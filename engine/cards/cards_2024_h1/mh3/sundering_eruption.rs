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

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

const GROUNDED: Objects = permanents(Filter::All(&[
    creature(),
    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
]));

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
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(GROUNDED),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ]))]),
        Printed::VolcanicFissure.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);
