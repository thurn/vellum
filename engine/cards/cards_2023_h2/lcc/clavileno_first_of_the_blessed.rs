// Generated from the card store by `just card header`: notes go below the end marker.
//! Clavileño, First of the Blessed {1}{W}{B}
//! Legendary Creature — Vampire Cleric, 2/2
//!
//! Whenever you attack, target attacking Vampire that isn't a Demon becomes a Demon in addition to
//! its other types. It gains "When this creature dies, draw a card and create a tapped 4/3 white
//! and black Vampire Demon creature token with flying."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Clavileño, First of the Blessed
static VAMPIRE_DEMON: CardDef = Token::VampireDemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ClavilenoFirstOfTheBlessed
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Not(&Filter::Subtype(Subtype::Demon)),
                Filter::Attacking,
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddSubtype(Subtype::Demon)],
                Duration::Indefinite,
            ),
            modify(target(), &[Modification::grant(0)], Duration::Indefinite),
        ]))])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Stop, Join::And])
            .refers(&[(0, Reference::It), (2, Reference::Name)]),
        Wording::of_grant(0).joined(&[Join::And]),
    ])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        draw(you(), 1),
        create_tapped_tokens(you(), &VAMPIRE_DEMON, 1),
    ]))])
    .card()
    .creating(&[&VAMPIRE_DEMON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
