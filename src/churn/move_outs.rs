//! The log lines for tenants who move out: in Modern, the tenants of one
//! kind of room who leave a floor for the same cause in one pass share a
//! line, so an hour that empties a whole floor tells it once.

use crate::facilities::Kind;
use crate::satisfaction::vacate_reason_text;
use crate::sim::{LogKind, Simulation};

/// A move-out's news, as `vacate_quietly` leaves it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum MoveOut {
    /// A line told on its own: an owner bought back, with its price and note.
    Told(String),
    /// A tenant who left, whose line can be shared with others like it.
    Tenant {
        kind: Kind,
        floor: i64,
        reason: &'static str,
    },
}

/// One line of the log, with the number of tenants it tells.
enum Line {
    Told(String),
    Tenants {
        kind: Kind,
        floor: i64,
        reason: &'static str,
        count: usize,
    },
}

#[doc(hidden)]
impl Simulation {
    /// Posts the lines for `outs`, in the order they came. In Modern a tenant
    /// joins the line of an earlier one of the same room kind, floor and
    /// cause ("10 tenants left Office on floor 12 (...)"); Classic tells each
    /// tenant on a line of its own.
    pub(crate) fn tell_move_outs(&mut self, outs: &[MoveOut]) {
        let grouped = self.mode.groups_move_outs();
        let mut lines: Vec<Line> = Vec::new();
        for out in outs {
            match *out {
                MoveOut::Told(ref text) => lines.push(Line::Told(text.clone())),
                MoveOut::Tenant {
                    kind,
                    floor,
                    reason,
                } => {
                    // A line per (room kind, floor, cause) at most, so the
                    // search is over a handful of lines even when many leave.
                    let earlier = if grouped {
                        lines.iter_mut().find(|line| {
                            matches!(line, Line::Tenants { kind: k, floor: f, reason: r, .. }
                                if *k == kind && *f == floor && *r == reason)
                        })
                    } else {
                        None
                    };
                    match earlier {
                        Some(Line::Tenants { count, .. }) => *count += 1,
                        _ => lines.push(Line::Tenants {
                            kind,
                            floor,
                            reason,
                            count: 1,
                        }),
                    }
                }
            }
        }
        for line in lines {
            let text = match line {
                Line::Told(text) => text,
                Line::Tenants {
                    kind,
                    floor,
                    reason,
                    count,
                } => {
                    let who = if count == 1 {
                        "A tenant".to_string()
                    } else {
                        format!("{count} tenants")
                    };
                    format!(
                        "{} left {} on {} ({}).",
                        who,
                        kind.facility().name,
                        self.floor_label(floor),
                        vacate_reason_text(reason)
                    )
                }
            };
            self.emit(&text, LogKind::Bad);
        }
    }
}
