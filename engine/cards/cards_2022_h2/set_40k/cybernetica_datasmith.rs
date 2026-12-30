// Generated from the card store by `just card header`: notes go below the end marker.
//! Cybernetica Datasmith {1}{U}{B}
//! Artifact Creature — Human Artificer, 0/1
//!
//! Protection from Robots
//! Field Reprogramming — {U}, {T}: Target player draws a card. Another target player creates a 4/4
//! colorless Robot artifact creature token with "This token can't block."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

static NO_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(Objects::This),
    when: When::Never,
};

static ROBOT: CardDef = Token::RobotToken
    .abilities(&[Ability::rule_change(&NO_BLOCK)])
    .card();

pub static CARD: CardDef = Printed::CyberneticaDatasmith
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Subtype(Subtype::Robot),
            ))],
        }),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .targeting(&[TargetSpec::player(), TargetSpec::player().distinct()])
            .effect(&sequence(&[
                draw(Players::Target(SpecIx::new(0)), 1),
                create_tokens(Players::Target(SpecIx::new(1)), &ROBOT, 1),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Field Reprogramming")])
    .card()
    .creating(&[&ROBOT]);
