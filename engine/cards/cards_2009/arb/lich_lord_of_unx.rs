// Generated from the card store by `just card header`: notes go below the end marker.
//! Lich Lord of Unx {1}{U}{B}
//! Creature — Zombie Wizard, 2/2
//!
//! {U}{B}, {T}: Create a 1/1 blue and black Zombie Wizard creature token.
//! {U}{U}{B}{B}: Target player loses X life and mills X cards, where X is the number of Zombies you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lich Lord of Unx

static ZOMBIE_WIZARD: CardDef = Token::ZombieWizardToken.card();

const YOUR_ZOMBIES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Zombie),
    yours(),
])));

pub static CARD: CardDef = Printed::LichLordOfUnx
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{B}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &ZOMBIE_WIZARD,
            1,
        )),
        Ability::activated(Cost::mana(mana("{U}{U}{B}{B}")))
            .where_x()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: target_player(),
                    amount: YOUR_ZOMBIES,
                },
                Effect::Mill {
                    player: target_player(),
                    count: YOUR_ZOMBIES,
                },
            ])),
    ])
    .card()
    .creating(&[&ZOMBIE_WIZARD]);
