// Generated from the card store by `just card header`: notes go below the end marker.
//! The Curse of Fenric {2}{G}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — For each player, destroy up to one target creature that player controls. For each creature
//! destroyed this way, its controller creates a 3/3 green Mutant creature token with deathtouch.
//! II — Target nontoken creature becomes a 6/6 legendary Horror creature named Fenric and loses all
//! abilities.
//! III — Target Mutant fights another target creature named Fenric.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Curse of Fenric
static MUTANT: CardDef = Token::MutantToken.keywords(Keywords::DEATHTOUCH).card();

pub static CARD: CardDef = Printed::TheCurseOfFenric
    .abilities(&[
        Ability::chapter(1)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .for_each_player(),
            )
            .effect(&sequence(&[
                destroy(target()),
                for_each_player(
                    each_player(),
                    &create_tokens_arriving(
                        that_player(),
                        &MUTANT,
                        Amount::ThoseOf(that_player()),
                        Arrival::NONE,
                    ),
                ),
            ])),
        Ability::chapter(2)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
            ])))
            .effect(&modify(
                target(),
                &[
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Horror),
                    Modification::AddSupertypes(Supertypes::LEGENDARY),
                    Modification::SetName("Fenric"),
                    Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
                    Modification::LoseAllAbilities,
                ],
                Duration::Indefinite,
            )),
        Ability::chapter(3)
            .targeting(&[
                TargetSpec::permanent(Filter::Subtype(Subtype::Mutant)),
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Named("Fenric"),
                ]))
                .distinct(),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .card()
    .creating(&[&MUTANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
