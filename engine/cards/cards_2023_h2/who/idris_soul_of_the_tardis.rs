// Generated from the card store by `just card header`: notes go below the end marker.
//! Idris, Soul of the TARDIS {1}{U}{R}
//! Legendary Creature — Human Incarnation, 3/3
//!
//! Vanishing 3
//! Imprint — When Idris enters, exile another artifact you control until Idris leaves the
//! battlefield.
//! Idris has all activated and triggered abilities of the exiled card and gets +X/+X, where X is
//! the exiled card's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ITS_ABILITIES: Lent = Lent {
    from: LentFrom::ExiledWithThis(Filter::Any),
    which: Lends::ActivatedAndTriggered,
};

static ITS_MANA_VALUE: Amount = Amount::ManaValue(Objects::ExiledWithThis);

pub static CARD: CardDef = Printed::IdrisSoulOfTheTardis
    .abilities(&[
        Ability::vanishing(3),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        when_enters(&sequence(&[
            choose(
                you(),
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    yours(),
                ]))),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile_until_this_leaves(those()),
        ]))
        .imprint(),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[
                Modification::Lend(&ITS_ABILITIES),
                Modification::plus_pt_by(&ITS_MANA_VALUE, &ITS_MANA_VALUE),
            ],
        }),
    ])
    .card();
