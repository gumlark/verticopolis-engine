//! The log lines for tenants who leave in the same hourly pass. In Modern,
//! tenants of one room kind who leave a floor for the same cause share one
//! line, so a floor that empties at once is told once; Classic keeps a line
//! per tenant. Only the news differs: every tenant still leaves.
use crate::clock::GameMode;
use crate::econ::rent_config;
use crate::facilities::Kind;
use crate::sim::Simulation;
use crate::tower::UnitState;

use super::walking_penalties::{hours, served};
use super::{put, seat, unit};

/// Offices at `xs` on `floor`, each on notice for a rent over the market's
/// (set at the top of the range, so the cause holds) and due to leave
/// within the hour.
fn leaving(sim: &mut Simulation, floor: i64, xs: &[i64]) -> Vec<i64> {
    let leave_at = sim.clock.minutes + 30.0;
    xs.iter()
        .map(|&x| {
            let id = put(sim, Kind::Office, floor, x);
            seat(sim, id, UnitState::Vacating, 0.0);
            let u = sim.tower.get_unit_mut(id).unwrap();
            u.rent = Some(rent_config(Kind::Office).unwrap().max);
            u.extras_mut().vacate_reason = Some("rent");
            u.extras_mut().vacate_at = Some(leave_at);
            id
        })
        .collect()
}

/// The log's move-out lines after an hour, once every office in `ids` left.
fn move_out_lines(sim: &mut Simulation, ids: &[i64]) -> Vec<String> {
    let before = sim.log.len();
    hours(sim, 1);
    for &id in ids {
        assert_eq!(unit(sim, id).state, UnitState::Empty, "every tenant left");
    }
    sim.log[before..]
        .iter()
        .filter(|e| e.text.contains(" left Office on "))
        .map(|e| e.text.clone())
        .collect()
}

#[test]
fn in_modern_tenants_leaving_one_floor_for_one_cause_share_a_line() {
    let mut sim = served(61, GameMode::Modern, 4, 3);
    let mut ids = leaving(&mut sim, 3, &[40, 60, 80]);
    ids.extend(leaving(&mut sim, 2, &[40]));
    let lines = move_out_lines(&mut sim, &ids);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("3 tenants left Office on floor 3 (")),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("A tenant left Office on floor 2 (")),
        "{lines:?}"
    );
}

#[test]
fn in_classic_each_tenant_who_leaves_keeps_a_line() {
    let mut sim = served(62, GameMode::Classic, 4, 3);
    let ids = leaving(&mut sim, 3, &[40, 60, 80]);
    let lines = move_out_lines(&mut sim, &ids);
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(
        lines
            .iter()
            .all(|l| l.starts_with("A tenant left Office on floor 3 (")),
        "{lines:?}"
    );
}
