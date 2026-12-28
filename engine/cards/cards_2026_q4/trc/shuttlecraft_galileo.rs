// Generated from the card store by `just card header`: notes go below the end marker.
//! Shuttlecraft Galileo {3}{W}
//! Legendary Artifact — Spacecraft, 3/3
//!
//! Landfall — Whenever a land you control enters, create a 1/1 red Officer creature token.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
//! 6+ | Flying
//! Whenever Shuttlecraft Galileo attacks, up to seven target attacking creatures gain flying until
//! end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Shuttlecraft Galileo
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::ShuttlecraftGalileo
    .abilities(&[
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&create_tokens(you(), &OFFICER, 1)),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<6>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Attacking]),
            )
            .range(0, 7),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card()
    .creating(&[&OFFICER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
