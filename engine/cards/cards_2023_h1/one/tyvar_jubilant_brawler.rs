// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyvar, Jubilant Brawler {1}{B}{G}
//! Legendary Planeswalker — Tyvar, loyalty 3
//!
//! You may activate abilities of creatures you control as though those creatures had haste.
//! +1: Untap up to one target creature.
//! −2: Mill three cards, then you may return a creature card with mana value 2 or less from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AS_THOUGH_HASTY: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::All {
            zone: Zone::Battlefield,
            filter: creature_you_control(),
        },
        rule: PermanentRule::ActivateAsThoughHasty,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TyvarJubilantBrawler
    .abilities(&[
        Ability::rule_change(&AS_THOUGH_HASTY),
        Ability::loyalty(1)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&Effect::Untap(target())),
        Ability::loyalty(-2).effect(&sequence(&[
            mill(you(), 3),
            sequence(&[
                may_choose(
                    you(),
                    cards_in(
                        Zone::Graveyard,
                        &you(),
                        Filter::All(&[creature(), mana_value_at_most(2)]),
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                return_to_battlefield(those()),
            ]),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();
