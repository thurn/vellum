// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm the Vault {2}{U}{R}
//! Legendary Enchantment
//!
//! Whenever one or more creatures you control deal combat damage to a player, create a Treasure
//! token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! At the beginning of your end step, if you control five or more artifacts, transform Storm the
//! Vault.
//!
//! Vault of Catlacan
//! Legendary Land
//!
//! (Transforms from Storm the Vault.)
//! {T}: Add one mana of any color.
//! {T}: Add {U} for each artifact you control.
// End of the generated card header.
// Provisional (unread 19349dcbcd21, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = card_with_shape(
    Card::StormTheVault,
    PrintedShape::StormTheVault,
    &[
        Printed::StormTheVault.abilities(&[
            Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(5),
                ))
                .effect(&transform(this())),
        ]),
        Printed::VaultOfCatlacan.abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(1)),
            Ability::mana_of(
                Cost::TAP,
                &[Term::counted(
                    ManaColor::Blue,
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
            ),
        ]),
    ],
)
.creating(&[&TREASURE]);
