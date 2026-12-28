// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Clone Master {5}{U}
//! Creature — Giant, 0/0
//!
//! Strange new worlds — You may have this creature enter as a copy of any creature on the
//! battlefield, except it isn't legendary and it has "This creature's power and toughness are each
//! equal to the number of differently named lands you control."
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_NAMES: Amount =
    Amount::Distinct(Quality::Name, &permanents(Filter::All(&[land(), yours()])));

pub static CARD: CardDef = Printed::ColossalCloneMaster
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &creature(),
        Some(ExceptIx::new(0)),
    ))])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[pt_are(&LAND_NAMES, &LAND_NAMES)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The copy counts distinct land names again after a land enters")
            .hand(P0, &[Card::ColossalCloneMaster, Card::Forest])
            .battlefield(P0, &[Card::Island; 6])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.casts(Card::ColossalCloneMaster),
                Resolve,
                ME.picks_up_to(Prop::Flier),
                ME.pt(Prop::Flier, 1, 1),
                ME.plays(Card::Forest),
                ME.pt(Prop::Flier, 2, 2),
                THEM.pt(Prop::Flier, 3, 1),
            ]),
        Scenario::new("A nonlegendary copy can stay alongside the legendary original")
            .hand(P0, &[Card::ColossalCloneMaster, Card::Forest])
            .interaction(&[Card::JeanLucMonCapitaine])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::JeanLucMonCapitaine,
                ],
            )
            .actions(&[
                ME.casts(Card::ColossalCloneMaster),
                Resolve,
                ME.picks_up_to(Card::JeanLucMonCapitaine),
                ME.controls(Card::JeanLucMonCapitaine, 2),
                ME.plays(Card::Forest),
                ME.controls(Card::JeanLucMonCapitaine, 2),
            ]),
    ];
}
