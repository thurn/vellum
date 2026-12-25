// Generated from the card store by `just card header`: notes go below the end marker.
//! Shilgengar, Sire of Famine {3}{B}{B}
//! Legendary Creature — Elder Demon, 6/6
//!
//! Flying
//! Sacrifice another creature: Create a Blood token. If you sacrificed an Angel this way, create a
//! number of Blood tokens equal to its toughness instead.
//! {W/B}{W/B}{W/B}, Sacrifice six Blood tokens: Return each creature card from your graveyard to
//! the battlefield with a finality counter on it. Those creatures are Vampires in addition to their
//! other types.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

const SACRIFICED: Objects = Objects::Paid(CostAction::Sacrifice);
const BLOOD_TOKENS: Filter = Filter::All(&[Filter::Subtype(Subtype::Blood), Filter::Token]);

pub static CARD: CardDef = Printed::ShilgengarSireOfFamine
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(creature())])).effect(
            &if_else(
                Condition::Is(SACRIFICED, Filter::Subtype(Subtype::Angel)),
                &create_tokens_arriving(
                    you(),
                    &BLOOD,
                    Amount::Toughness(SACRIFICED),
                    Arrival::NONE,
                ),
                &create_tokens(you(), &BLOOD, 1),
            ),
        ),
        Ability::activated(Cost::of(
            mana("{W/B}{W/B}{W/B}"),
            &[CostPart::sacrifice_n(BLOOD_TOKENS, 6)],
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: cards_in(Zone::Graveyard, &Players::You, creature()),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            attacking_if: None,
            counters_if: None,
            counters: &[(CounterKind::Finality, Amount::Fixed(1))],
            changed: &[Modification::AddSubtype(Subtype::Vampire)],
        })),
    ])
    .card()
    .creating(&[&BLOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHILGENGAR: &str = Card::ShilgengarSireOfFamine;
    const ANGEL: &str = Card::SerraAngel;
    const BEARS: &str = Card::GrizzlyBears;
    const THOPTER: &str = Card::Ornithopter;
    const SWAMP: &str = Card::Swamp;
    const BLOOD: &str = "Blood Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An Angel's toughness in Blood, then the creatures return as Vampires")
                .interaction(&[ANGEL])
                .battlefield(
                    P0,
                    &[SHILGENGAR, ANGEL, BEARS, THOPTER, SWAMP, SWAMP, SWAMP],
                )
                .actions(&[
                    ME.activates(SHILGENGAR, 0),
                    ME.picks(ANGEL),
                    Resolve,
                    ME.controls(BLOOD, 4),
                    ME.activates(SHILGENGAR, 0),
                    ME.picks(BEARS),
                    Resolve,
                    ME.activates(SHILGENGAR, 0),
                    Resolve,
                    ME.controls(BLOOD, 6),
                    ME.activates(SHILGENGAR, 1),
                    Resolve,
                    ME.controls(BLOOD, 0),
                    ME.controls(ANGEL, 1),
                    ME.controls(BEARS, 1),
                    ME.has_subtype(BEARS, Subtype::Vampire, true),
                ]),
        ];
}
