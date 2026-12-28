// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Ranks of HYDRA {3}{B}
//! Sorcery
//!
//! For each opponent, you create a 2/1 black Villain creature token with menace.
//! Whenever your commander enters or attacks, you may pay {1}{B}. If you do, return this card from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Endless Ranks of HYDRA
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

const YOUR_COMMANDER: Filter = Filter::All(&[Filter::Commander, Filter::Owned(&Players::You)]);
const COMMANDER_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(YOUR_COMMANDER),
);
const COMMANDER_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(YOUR_COMMANDER),
);
const COMMANDER_ENTERS_OR_ATTACKS: Trigger = COMMANDER_ENTERS.also(&COMMANDER_ATTACKS);

pub static CARD: CardDef = Printed::EndlessRanksOfHydra
    .abilities(&[
        Ability::spell().effect(&create_tokens_arriving(
            you(),
            &VILLAIN,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::triggered(&COMMANDER_ENTERS_OR_ATTACKS)
            .in_graveyard()
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::mana(mana("{1}{B}"))),
                if_then(Condition::Did, &return_to_hand(this())),
            ])),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&VILLAIN]);
