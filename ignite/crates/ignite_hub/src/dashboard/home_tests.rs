use ignite_core::config::PoolConfig;
use ignite_core::fleet::FleetSettings;
use ignite_core::protocol::tickets::Status;

use super::super::data::{Card, Forecasts, HomeCard, by_recency};
use super::{AUTOMATIC, automatic_group, page};

fn ticket(id: &str, labels: &[&str]) -> HomeCard {
    HomeCard {
        card: Card {
            id: id.to_owned(),
            parent: None,
            title: format!("ticket {id}"),
            ticket_type: "bug".to_owned(),
            status: Status::Open,
            allocation: Some(200),
            assignee: None,
            updated_at: "2026-11-17T00:00:00Z".to_owned(),
            active_at: None,
            pins: ignite_core::pins::Pins::default(),
            ready: None,
        },
        labels: labels.iter().map(|label| (*label).to_owned()).collect(),
        machine: None,
        provider: None,
        model: None,
        cloud: false,
        source: None,
        inherited_allocation: None,
    }
}

#[test]
fn a_card_names_the_machine_working_it_not_the_session() {
    let mut cards = [ticket("Tw1", &[])];
    cards[0].card.status = Status::InProgress;
    cards[0].card.assignee = Some("local_0123456789abcdef".to_owned());
    cards[0].machine = Some("multivac.local".to_owned());
    let body = page(
        "/",
        &cards,
        &Forecasts::default(),
        Vec::new(),
        "0",
        &FleetSettings::default(),
        None,
        None,
        "",
    )
    .body;
    assert!(body.contains("Multivac"), "{body}");
    assert!(!body.contains("session 012345"), "{body}");
}

/// A card tags its allocation, machine and model once each: what runs it while it is in
/// progress, else what it is pinned to. A running ticket names the model its session reports;
/// otherwise the model is the provider's model for the ticket's tier. A ticket with no
/// allocation of its own shows the one it inherits. A ticket a cloud session works shows `Cloud`.
#[test]
fn a_card_tags_its_allocation_machine_and_model_once() {
    let mut cards = [
        ticket("Tw1", &["tier:opus"]),
        ticket("Tw2", &["tier:opus"]),
        ticket("Tw3", &["tier:opus"]),
        ticket("Tw4", &[]),
    ];
    cards[0].card.status = Status::InProgress;
    cards[0].card.assignee = Some("local_0123456789abcdef".to_owned());
    cards[0].machine = Some("multivac.local".to_owned());
    cards[0].provider = Some("claude".to_owned());
    cards[0].model = Some("claude-sonnet-5-5".to_owned());
    cards[0].card.pins.machine = Some("multivac".to_owned());
    cards[1].card.pins.machine = Some("jarvis".to_owned());
    cards[1].card.pins.provider = Some("agy-gemini".to_owned());
    cards[2].card.allocation = None;
    cards[2].inherited_allocation = Some(100);
    cards[3].card.status = Status::InProgress;
    cards[3].card.pins.machine = Some("cygnus".to_owned());
    cards[3].cloud = true;
    let mut pool = PoolConfig::default();
    for (provider, id) in [
        ("claude", "claude-opus-5-5"),
        ("agy-gemini", "gemini-4-neon"),
    ] {
        pool.models.insert(
            provider.to_owned(),
            [("opus".to_owned(), id.to_owned())].into(),
        );
    }
    let body = page(
        "/",
        &cards,
        &Forecasts::default(),
        Vec::new(),
        "0",
        &FleetSettings::default(),
        None,
        Some(&pool),
        "",
    )
    .body;
    let chip = |text: &str, tip: &str| {
        format!(
            "<span class=\"c-chip c-tone-neutral\" data-tip=\"{tip}\" tabindex=\"0\">{text}</span>"
        )
    };
    // The active card shows twice: under Active and under All.
    assert_eq!(body.matches("Multivac").count(), 2, "{body}");
    for expected in [
        chip("Multivac", "Running on this machine"),
        chip("sonnet", "Running on this model"),
        chip("Jarvis", "Pinned to this machine"),
        chip("neon", "Assigned to this model"),
        chip("opus", "Assigned to this tier"),
        chip("200", "Allocation"),
        chip("100", "Allocation inherited"),
        chip("Cloud", "Running in the cloud"),
    ] {
        assert!(body.contains(&expected), "{expected} in {body}");
    }
    assert!(!body.contains("agy-gemini"), "{body}");
    // A cloud session's card names the cloud, not the machine it is pinned to.
    assert!(!body.contains("Cygnus"), "{body}");
}

fn group_of(labels: &[&str]) -> Option<&'static str> {
    let labels: Vec<String> = labels.iter().map(|label| (*label).to_owned()).collect();
    automatic_group(&labels).map(|index| AUTOMATIC[index].0)
}

#[test]
fn tickets_the_hub_files_are_grouped_by_the_labels_it_puts_on_them() {
    assert_eq!(
        group_of(&["regression", "check:rust", "hub"]),
        Some("Regressions")
    );
    assert_eq!(
        group_of(&["flaky", "check:ui", "hub"]),
        Some("Flaky checks")
    );
    assert_eq!(
        group_of(&["machine", "needs:jarvis", "hub"]),
        Some("Machine faults")
    );
    assert_eq!(group_of(&["hub"]), Some("Filed by the hub"));
}

#[test]
fn labels_nothing_files_any_more_form_no_group() {
    assert_eq!(group_of(&["role:justiciar"]), None);
    assert_eq!(group_of(&["role:steward"]), None);
    assert_eq!(group_of(&["tier:opus"]), None);
}

#[test]
fn imported_tickets_keep_their_groups() {
    assert_eq!(group_of(&["flaky-check"]), Some("Flaky checks"));
    assert_eq!(group_of(&["b3d-sweep"]), Some("Sweep and nightly failures"));
}

fn home(cards: &[HomeCard], attention: Vec<String>) -> String {
    page(
        "/",
        cards,
        &Forecasts::default(),
        attention,
        "0",
        &FleetSettings::default(),
        None,
        None,
        "",
    )
    .body
}

/// Justiciar and incident tickets come before everything else, whatever their status, and show
/// nowhere else on the page.
#[test]
fn justiciar_and_incident_tickets_are_the_first_section() {
    let mut cards = [
        ticket("Tt1", &[]),
        ticket("Tr1", &["regression", "hub"]),
        ticket("Jj1", &["justiciar", "tier:opus", "hub"]),
        ticket("Ii1", &["incident", "tier:high"]),
        ticket("Tc1", &["ci-incident"]),
    ];
    cards[2].card.status = Status::InProgress;
    cards[3].card.status = Status::Deferred;
    let body = home(&cards, vec!["<p>asks a person</p>".to_owned()]);
    let (_, rest) = body.split_once("id=\"incidents\"").unwrap();
    let (incidents, rest) = rest.split_once("id=\"attention\"").unwrap();
    for title in ["ticket Jj1", "ticket Ii1", "ticket Tc1"] {
        assert!(incidents.contains(title), "{title} in {incidents}");
        assert!(!rest.contains(title), "{title} in {rest}");
    }
    for title in ["ticket Tt1", "ticket Tr1"] {
        assert!(!incidents.contains(title), "{title} in {incidents}");
        assert!(rest.contains(title), "{title} in {rest}");
    }
    assert!(rest.contains(">Regressions"), "{rest}");
    assert!(body.find("href=\"#incidents\"").unwrap() < body.find("href=\"#attention\"").unwrap());
    // Each card's ID follows the emoji for its kind of work.
    for (emoji, id) in [("⚖️", "Jj1"), ("🚨", "Ii1"), ("⏪", "Tr1"), ("⚒️", "Tt1")] {
        let marked = format!("{emoji}</span><span class=\"c-mono\">{id}<");
        assert!(body.contains(&marked), "{marked} in {body}");
    }
}

#[test]
fn a_home_page_with_no_incident_has_no_incidents_section() {
    let body = home(&[ticket("Tt1", &[])], Vec::new());
    assert!(!body.contains("incidents"), "{body}");
}

#[test]
fn the_most_recently_updated_ticket_comes_first_whatever_its_status() {
    let mut cards = [
        ticket("Told", &[]),
        ticket("Tnew", &[]),
        ticket("Tmid", &[]),
    ];
    cards[0].card.updated_at = "2026-11-01T00:00:00Z".to_owned();
    cards[1].card.updated_at = "2026-11-18T00:00:00Z".to_owned();
    cards[1].card.status = Status::Blocked;
    cards[2].card.updated_at = "2026-11-10T00:00:00Z".to_owned();
    cards[2].card.allocation = Some(50);
    cards.sort_by(|left, right| by_recency(&left.card, &right.card));
    let ids: Vec<&str> = cards.iter().map(|card| card.card.id.as_str()).collect();
    assert_eq!(ids, ["Tnew", "Tmid", "Told"]);
}

/// Parked epics are the last section of the ticket list, apart from the epics workers can take.
#[test]
fn parked_epics_have_their_own_section_after_every_other() {
    let mut cards = [
        ticket("Tzero", &[]),
        ticket("Tunreleased", &[]),
        ticket("Tinherits", &[]),
        ticket("Tactive", &[]),
        ticket("Twaits", &[]),
    ];
    for card in &mut cards[..4] {
        card.card.ticket_type = "epic".to_owned();
    }
    cards[0].card.allocation = Some(0);
    cards[1].card.status = Status::PendingApproval;
    cards[2].card.allocation = None;
    cards[2].inherited_allocation = Some(0);
    cards[4].card.status = Status::Deferred;
    let body = page(
        "/",
        &cards,
        &Forecasts::default(),
        Vec::new(),
        "0",
        &FleetSettings::default(),
        None,
        None,
        "",
    )
    .body;
    let (before, parked) = body.split_once("id=\"parked-epics\"").unwrap();
    for title in ["ticket Tactive", "ticket Twaits"] {
        assert!(before.contains(title) && !parked.contains(title), "{title}");
    }
    for title in ["ticket Tzero", "ticket Tunreleased", "ticket Tinherits"] {
        assert!(parked.contains(title) && !before.contains(title), "{title}");
    }
}
