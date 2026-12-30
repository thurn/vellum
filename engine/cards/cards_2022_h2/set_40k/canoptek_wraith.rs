// Generated from the card store by `just card header`: notes go below the end marker.
//! Canoptek Wraith {3}
//! Artifact Creature — Wraith, 2/1
//!
//! Wraith Form — This creature can't be blocked.
//! Transdimensional Scout — When this creature deals combat damage to a player, you may pay {3} and
//! sacrifice it. If you do, choose a land you control. Then search your library for up to two basic
//! land cards which have the same name as the chosen land, put them onto the battlefield tapped,
//! then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Choose a land you control".
static YOUR_LANDS: Objects = permanents(Filter::All(&[Filter::Types(Types::LAND), yours()]));
/// The land chosen.
static CHOSEN_LAND: Objects = those();

pub static CARD: CardDef = Printed::CanoptekWraith
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(mana("{3}"), &[CostPart::SACRIFICE])),
            if_then(
                if_you_do(),
                &sequence(&[
                    choose(you(), YOUR_LANDS, Prompt::new(Purpose::Choose).most(1)),
                    Effect::Search {
                        player: Players::You,
                        filter: Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Supertypes(Supertypes::BASIC),
                            Filter::SameNameAs(&CHOSEN_LAND),
                        ]),
                        count: Amount::Fixed(2),
                        found: Found::OntoBattlefieldTapped,
                    },
                ]),
            ),
        ])),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Wraith Form"),
        FlavorWord::new(1, "Transdimensional Scout"),
    ])
    .card();
