// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Jonathan Archer {2}{G}
//! Legendary Creature — Human Officer, 3/3
//!
//! When Captain Archer enters, create Porthos, a legendary 1/1 green Dog creature token.
//! Federation — {G}, {T}: Target creature you control gets +X/+X until end of turn, where X is the
//! number of creature types among non-Borg creatures you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Captain Jonathan Archer
static PORTHOS: CardDef = Token::Porthos.card();

const CREWS: Amount = Amount::Distinct(
    Quality::CreatureType,
    &permanents(Filter::All(&[
        creature(),
        yours(),
        Filter::Not(&Filter::Subtype(Subtype::Borg)),
    ])),
);

pub static CARD: CardDef = Printed::CaptainJonathanArcher
    .abilities(&[
        when_enters(&create_tokens(you(), &PORTHOS, 1)),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::pt_by(&CREWS, &CREWS, PtSigns::Plus)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Federation")])
    .card()
    .creating(&[&PORTHOS]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
