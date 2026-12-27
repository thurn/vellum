//! `GET /machines/versions`: the Ignite commit the hub runs, and the one each registered machine
//! reported in its last heartbeat, with when that was. `ignite status` shows them next to the
//! release branch, and `ignite wait deploy-<commit>` waits until they reach a release. It also
//! gives each machine's state and installed compilers, which `ignite land` reads before it lands a
//! new compiler pin.
//!
//! It only reads, like the dashboard's machines page, so it needs no writer's token.

use rusqlite::{Connection, OptionalExtension};
use serde_json::json;

use ignite_core::ids::MachineId;
use ignite_core::protocol::fleet::{FleetVersions, MachineVersion};
use ignite_core::time::Timestamp;
use ignite_store::hub::fleet_toolchains;

use super::dispatch::HUB_VERSION;
use super::{Request, Response};

/// The response if this module owns the request's path.
pub fn handle(conn: &mut Connection, request: &Request, _now: Timestamp) -> Option<Response> {
    if request.path != "/machines/versions" {
        return None;
    }
    if request.method != "GET" {
        return Some(failure(405, "use GET for /machines/versions"));
    }
    Some(match versions(conn) {
        Ok(versions) => Response::json(200, &json!(versions)),
        Err(error) => failure(500, &error.to_string()),
    })
}

/// The machines whose daemons reported to the hub within `within_s` seconds of `now`, with the
/// Ignite commit each runs. A cloud session's refused delegate request names them.
pub fn running_daemons(
    conn: &Connection,
    now: Timestamp,
    within_s: f64,
) -> Vec<crate::delegations::Daemon> {
    versions(conn)
        .map_or_default(|fleet| fleet.machines)
        .into_iter()
        .filter(|m| now.seconds_since(m.last_seen) < within_s)
        .map(|m| crate::delegations::Daemon {
            name: m.name,
            version: m.version,
        })
        .collect()
}

fn versions(conn: &Connection) -> rusqlite::Result<FleetVersions> {
    let hub_version: Option<String> = conn
        .query_row(
            "SELECT value FROM meta WHERE key = ?1",
            [HUB_VERSION],
            |row| row.get(0),
        )
        .optional()?;
    // A record that a later registration under its name replaced never runs a release again.
    let settings = ignite_store::hub::fleet_settings::settings(conn).unwrap_or_default();
    let mut statement = conn.prepare(
        "SELECT id, name, version, last_seen, toolchains FROM machines WHERE replaced_by IS NULL
         ORDER BY name, id",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, Option<String>>(4)?,
        ))
    })?;
    let mut machines = Vec::new();
    for row in rows {
        let (id, name, version, last_seen, toolchains) = row?;
        // A row the hub cannot read back is left out rather than failing the whole answer.
        let (Ok(machine), Ok(last_seen)) = (MachineId::new(id), Timestamp::parse(&last_seen))
        else {
            continue;
        };
        let setting = settings.machines.get(&name);
        machines.push(MachineVersion {
            machine,
            state: setting.map_or_default(|s| s.state),
            state_until: setting.and_then(|s| s.state_until),
            toolchains: fleet_toolchains::parse(toolchains.as_deref()),
            name,
            version,
            last_seen,
        });
    }
    Ok(FleetVersions {
        hub_version: hub_version.unwrap_or_default(),
        machines,
    })
}

fn failure(status: u16, message: &str) -> Response {
    Response::json(status, &json!({ "error": message }))
}

#[cfg(test)]
mod tests {
    use ignite_core::config::Os;
    use ignite_core::protocol::hub::{Heartbeat, MachineRegister};
    use ignite_store::hub;

    use super::*;
    use crate::routes::dispatch::set_hub_version;

    fn get(conn: &mut Connection, method: &str) -> Response {
        let request = Request {
            method: method.to_owned(),
            path: "/machines/versions".to_owned(),
            query: Vec::new(),
            writer: None,
            body: Vec::new(),
            headers: Vec::new(),
        };
        handle(conn, &request, Timestamp::EPOCH).unwrap()
    }

    fn register(conn: &mut Connection, id: &str, name: &str, at: f64) {
        ignite_store::hub::fleet::register(
            conn,
            &MachineRegister {
                machine: MachineId::new(id).unwrap(),
                name: name.to_owned(),
                os: Os::Macos,
                cores: 8,
                memory_mb: 1024,
                families: Vec::new(),
                version: "aaaaaaa".to_owned(),
            },
            Timestamp::EPOCH,
        )
        .unwrap();
        beat(conn, id, at, None);
    }

    fn beat(
        conn: &mut Connection,
        id: &str,
        at: f64,
        toolchains: Option<Vec<ignite_core::toolchain::Installed>>,
    ) {
        ignite_store::hub::fleet::heartbeat(
            conn,
            &Heartbeat {
                booted_at: None,
                toolchains,
                operations: Vec::new(),
                tip_activity: None,
                tip_rounds_without_verdict: None,
                tree_volumes: None,
                sample: None,
                capacity: None,
                machine: MachineId::new(id).unwrap(),
                version: "bbbbbbb".to_owned(),
                workers: Vec::new(),
                cli_apps: Vec::new(),
                families: None,
            },
            Timestamp::EPOCH.plus_seconds(at),
        )
        .unwrap();
    }

    /// The hub and each machine, by name, with the version of its last heartbeat.
    #[test]
    fn answers_the_hub_and_each_machine() {
        let mut conn = hub::open_in_memory().unwrap();
        set_hub_version(&conn, "ccccccc").unwrap();
        register(&mut conn, "m-2", "multivac", 20.0);
        register(&mut conn, "m-1", "jarvis", 10.0);
        let reply = get(&mut conn, "GET");
        assert_eq!(reply.status, 200);
        let versions: FleetVersions = serde_json::from_slice(&reply.body).unwrap();
        assert_eq!(versions.hub_version, "ccccccc");
        let names: Vec<_> = versions.machines.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["jarvis", "multivac"]);
        assert_eq!(versions.machines[0].version, "bbbbbbb");
        assert_eq!(
            versions.machines[1].last_seen,
            Timestamp::EPOCH.plus_seconds(20.0)
        );
        assert_eq!(get(&mut conn, "POST").status, 405);
    }

    #[test]
    fn the_fleet_json_carries_the_last_heartbeat_version_and_accepts_older_hubs() {
        use ignite_core::fleet::FleetView;

        let mut conn = hub::open_in_memory().unwrap();
        register(&mut conn, "m-1", "host", 10.0);
        let request = Request {
            method: "GET".into(),
            path: "/fleet".into(),
            query: Vec::new(),
            writer: None,
            body: Vec::new(),
            headers: Vec::new(),
        };
        let reply = crate::routes::fleet::handle(&mut conn, &request, Timestamp::EPOCH).unwrap();
        assert_eq!(reply.status, 200);
        let view: FleetView = serde_json::from_slice(&reply.body).unwrap();
        let mut wire = json!(view);
        let machine = wire["machines"][0].as_object_mut().unwrap();
        assert_eq!(machine.remove("version"), Some(json!("bbbbbbb")));
        let legacy: FleetView = serde_json::from_value(wire.clone()).unwrap();
        assert!(legacy.machines[0].version.is_empty());
        assert_eq!(json!(legacy), wire);
    }

    /// A heartbeat that lists no compilers, as an older daemon's, keeps the list the hub holds.
    #[test]
    fn answers_each_machines_state_and_the_compilers_it_last_reported() {
        use ignite_core::fleet::{FleetSettings, MachineSetting, MachineState};
        use ignite_core::toolchain::Installed;

        let mut conn = hub::open_in_memory().unwrap();
        register(&mut conn, "m-1", "jarvis", 10.0);
        let installed = vec![Installed {
            version: "1.98.1".to_owned(),
            components: ["rustc-aarch64-apple-darwin".to_owned()].into(),
        }];
        beat(&mut conn, "m-1", 20.0, Some(installed.clone()));
        beat(&mut conn, "m-1", 30.0, None);
        let off = MachineSetting {
            state: MachineState::Off,
            ..MachineSetting::default()
        };
        let mut settings = FleetSettings::default();
        settings.machines.insert("jarvis".to_owned(), off);
        ignite_store::hub::fleet_settings::put(&mut conn, 0, settings, "test", Timestamp::EPOCH)
            .unwrap();

        let reply = get(&mut conn, "GET");

        let versions: FleetVersions = serde_json::from_slice(&reply.body).unwrap();
        assert_eq!(versions.machines[0].toolchains, Some(installed));
        assert_eq!(versions.machines[0].state, MachineState::Off);
    }

    /// A machine reinstalled under its name registers with a new ID; only the new record is
    /// listed, so a deploy wait does not name the old one as silent.
    #[test]
    fn leaves_out_a_replaced_record() {
        let mut conn = hub::open_in_memory().unwrap();
        register(&mut conn, "m-old", "cygnus", 10.0);
        register(&mut conn, "m-new", "cygnus", 20.0);
        let reply = get(&mut conn, "GET");
        let versions: FleetVersions = serde_json::from_slice(&reply.body).unwrap();
        let ids: Vec<_> = versions
            .machines
            .iter()
            .map(|m| m.machine.as_str())
            .collect();
        assert_eq!(ids, ["m-new"]);
    }
}
