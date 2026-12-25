// Generated from the card store by `just card header`: notes go below the end marker.
//! Pia Nalaar {2}{R}
//! Legendary Creature — Human Artificer, 2/2
//!
//! When Pia Nalaar enters, create a 1/1 colorless Thopter artifact creature token with flying.
//! {1}{R}: Target artifact creature gets +1/+0 until end of turn.
//! {1}, Sacrifice an artifact: Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 7a99b46b2369, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pia Nalaar
static THOPTER: CardDef = Token::ThopterTokenC.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::PiaNalaar
    .abilities(&[
        when_enters(&create_tokens(you(), &THOPTER, 1)),
        Ability::activated(Cost::mana(mana("{1}{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(target()),
                when: When::Never,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&THOPTER]);
