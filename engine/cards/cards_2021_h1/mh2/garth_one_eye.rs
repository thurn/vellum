// Generated from the card store by `just card header`: notes go below the end marker.
//! Garth One-Eye {W}{U}{B}{R}{G}
//! Legendary Creature — Human Wizard, 5/5
//!
//! {T}: Choose a card name that hasn't been chosen from among Disenchant, Braingeyser, Terror,
//! Shivan Dragon, Regrowth, and Black Lotus. Create a copy of the card with the chosen name. You
//! may cast the copy. (You still pay its costs.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GarthOneEye
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&may_cast_copy_of_unchosen(&[
            Card::Disenchant,
            Card::Braingeyser,
            Card::Terror,
            Card::ShivanDragon,
            Card::Regrowth,
            Card::BlackLotus,
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GARTH: &str = Card::GarthOneEye;
    const ALCHEMIST: &str = Card::AphettoAlchemist;
    const DRAGON: &str = Card::ShivanDragon;
    const LOTUS: &str = Card::BlackLotus;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        // The copy is paid for, and the Dragon it becomes is a token.
        Scenario::new("a copy of Shivan Dragon is cast for its mana cost")
            .battlefield(
                P0,
                &[
                    GARTH, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .actions(&[
                ME.activates(GARTH, 0),
                Resolve,
                ME.chooses_card_to_copy(DRAGON),
                ME.chooses(DecisionKind::CastOffer, DRAGON),
                stack(1),
                Resolve,
                ME.controls(DRAGON, 1),
                ME.token_pt(DRAGON, 5, 5),
                ME.tapped(MOUNTAIN, 6),
            ]),
        Scenario::new("a copy of Black Lotus is cast for no mana")
            .battlefield(P0, &[GARTH])
            .actions(&[
                ME.activates(GARTH, 0),
                Resolve,
                ME.chooses_card_to_copy(LOTUS),
                ME.chooses(DecisionKind::CastOffer, LOTUS),
                stack(1),
                Resolve,
                ME.controls(LOTUS, 1),
            ]),
        // The name is used up though the copy was not cast.
        Scenario::new("a name chosen before is not offered again even if its copy was not cast")
            .interaction(&[ALCHEMIST])
            .battlefield(P0, &[GARTH, ALCHEMIST, Card::Island, Card::Island])
            .actions(&[
                ME.activates(GARTH, 0),
                Resolve,
                ME.deciding(DecisionKind::Mode, 6),
                ME.chooses_card_to_copy(LOTUS),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.controls(LOTUS, 0),
                ME.activates(ALCHEMIST, 0),
                ME.targets(GARTH),
                Resolve,
                ME.activates(GARTH, 0),
                Resolve,
                ME.deciding(DecisionKind::Mode, 5),
                ME.chooses_card_to_copy(Card::Braingeyser),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                stack(0),
            ]),
        // His first activation is below the second on the stack, so it resolves after he has gone.
        Scenario::new("a name chosen before Garth left is not offered to his other ability")
            .interaction(&[ALCHEMIST, Card::Unsummon])
            .battlefield(
                P0,
                &[GARTH, ALCHEMIST, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Card::Unsummon])
            .actions(&[
                ME.activates(GARTH, 0),
                ME.activates(ALCHEMIST, 0),
                ME.targets(GARTH),
                Resolve,
                ME.activates(GARTH, 0),
                stack(2),
                Resolve,
                ME.chooses_card_to_copy(LOTUS),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.casts(Card::Unsummon),
                ME.targets(GARTH),
                Resolve,
                ME.has(Zone::Hand, GARTH, 1),
                stack(1),
                Resolve,
                ME.deciding(DecisionKind::Mode, 5),
                ME.chooses_card_to_copy(Card::Braingeyser),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                stack(0),
            ]),
        // X is announced as any other spell's is, and paid.
        Scenario::new("a copy of Braingeyser draws the X its caster pays")
            .battlefield(
                P0,
                &[
                    GARTH,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .actions(&[
                ME.activates(GARTH, 0),
                Resolve,
                ME.chooses_card_to_copy(Card::Braingeyser),
                ME.chooses(DecisionKind::CastOffer, Card::Braingeyser),
                ME.x(2),
                ME.targets_player(ME),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.has(Zone::Graveyard, Card::Braingeyser, 0),
            ]),
        // The copy is outside the game, which is "anywhere other than your hand".
        Scenario::new("mana for spells cast from anywhere but a hand pays for the copy")
            .interaction(&[Card::MmmenonTheRightHand])
            .battlefield(
                P0,
                &[
                    GARTH,
                    Card::MmmenonTheRightHand,
                    Card::Ornithopter,
                    Card::Ornithopter,
                ],
            )
            .actions(&[
                ME.activates(GARTH, 0),
                Resolve,
                ME.chooses_card_to_copy(Card::Braingeyser),
                ME.chooses(DecisionKind::CastOffer, Card::Braingeyser),
                ME.targets_player(ME),
                ME.tapped(Card::Ornithopter, 2),
            ]),
        // Garth is left on the battlefield, but the copy can't be cast from outside a hand.
        Scenario::new("Avatar's Wrath stops an opponent's Garth from casting the copy")
            .interaction(&[Card::AvatarsWrath])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .battlefield(P1, &[GARTH])
            .hand(P0, &[Card::AvatarsWrath])
            .actions(&[
                ME.casts(Card::AvatarsWrath),
                ME.target_count(1),
                THEM.passes(),
                THEM.activates(GARTH, 0),
                Resolve,
                THEM.chooses_card_to_copy(LOTUS),
                stack(0),
                THEM.controls(LOTUS, 0),
                // An offer to cast it would still be open here.
                advance_to(1, TurnStep::End),
                THEM.controls(LOTUS, 0),
            ]),
    ];
}
