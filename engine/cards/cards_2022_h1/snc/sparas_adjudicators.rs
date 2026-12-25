// Generated from the card store by `just card header`: notes go below the end marker.
//! Spara's Adjudicators {2}{G}{W}{U}
//! Creature — Cat Citizen, 4/4
//!
//! When this creature enters, target creature an opponent controls can't attack or block until your
//! next turn.
//! {2}, Exile this card from your hand: Target land gains "{T}: Add {G}, {W}, or {U}" until this
//! card is cast from exile. You may cast this card for as long as it remains exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparasAdjudicators
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::AttackOrBlock(target()),
                    when: When::Never,
                },
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::EXILE]))
            .in_hand()
            .target(&TargetSpec::permanent(land()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::grant(0)],
                    Duration::UntilThisCardCastFromExile,
                ),
                permit_cast(
                    you(),
                    Objects::ThisIn(Zone::Exile),
                    Duration::Indefinite,
                    CastTerms::PLAIN,
                ),
            ])),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet {
        colors: 0b1_0011,
        amount: 1,
    })])
    .card();
