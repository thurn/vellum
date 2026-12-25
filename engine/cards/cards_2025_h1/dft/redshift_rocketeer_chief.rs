// Generated from the card store by `just card header`: notes go below the end marker.
//! Redshift, Rocketeer Chief {R}{G}
//! Legendary Creature — Goblin Pilot, 2/3
//!
//! Vigilance
//! {T}: Add X mana of any one color, where X is Redshift's power. Spend this mana only to activate
//! abilities.
//! Exhaust — {10}{R}{G}: Put any number of permanent cards from your hand onto the battlefield.
//! (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONLY_ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Any),
    rider: None,
};

const CHOOSE: Effect = may_choose_hidden(
    you(),
    cards_in(Zone::Hand, &you(), Filter::Types(Types::PERMANENT)),
    Prompt::new(Purpose::Choose)
        .any_number()
        .places(Place::Battlefield, Place::None),
);

const PUT: Effect = put_onto_battlefield(&PutOnto {
    objects: those(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
});

pub static CARD: CardDef = Printed::RedshiftRocketeerChief
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Power(Objects::This))],
        )
        .spent_only(&ONLY_ABILITIES),
        Ability::activated(Cost::of(mana("{10}{R}{G}"), &[]))
            .effect(&sequence(&[CHOOSE, PUT]))
            .exhaust(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
