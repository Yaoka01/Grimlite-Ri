//! Party synchronization for multi-account progression (up to 5 accounts).
//!
//! All account tabs run inside one GUI process, so synchronization is an
//! in-process registry keyed by group name. A script reaches a barrier with
//! `CmdPartySync`; the engine blocks there until every expected member of the
//! group has arrived at the same barrier (and, when requested, stands on the
//! same map/cell). A member that disconnects or stops is withdrawn from the
//! arrival set, so the group keeps waiting with a visible status instead of
//! silently running ahead. The GUI reads [`snapshot`] for monitoring and can
//! [`force_release`] a barrier manually when the user decides to proceed.
//!
//! Barriers are generational: after a release the generation increments, so a
//! script loop that reaches the same barrier name again waits for the next
//! round instead of being released by the previous one.

use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

/// Hard cap from the game itself: an AQW party holds at most 5 players.
pub const MAX_PARTY_SIZE: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberState {
    /// Arrived at the barrier and waiting for the rest of the group.
    Waiting,
    /// Barrier released; member is running again.
    Released,
    /// Member lost its game connection while the group was waiting.
    Disconnected,
    /// Member's bot was stopped while the group was waiting.
    Stopped,
}

impl MemberState {
    pub fn label(self) -> &'static str {
        match self {
            MemberState::Waiting => "menunggu",
            MemberState::Released => "jalan",
            MemberState::Disconnected => "disconnect",
            MemberState::Stopped => "berhenti",
        }
    }
}

#[derive(Clone, Debug)]
pub struct MemberSnapshot {
    pub name: String,
    pub barrier: String,
    pub state: MemberState,
    pub map: String,
    pub cell: String,
    pub waiting_secs: u64,
    pub last_error: String,
    pub level: i32,
}

#[derive(Clone, Debug)]
pub struct BarrierSnapshot {
    pub name: String,
    pub generation: u64,
    pub arrived: usize,
    pub expected: usize,
    /// Members present but not on the group's map/cell.
    pub mismatched: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct GroupSnapshot {
    pub name: String,
    pub party_size: usize,
    pub members: Vec<MemberSnapshot>,
    pub barriers: Vec<BarrierSnapshot>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PollOutcome {
    Released,
    Waiting {
        arrived: usize,
        expected: usize,
        mismatched: Vec<String>,
    },
}

#[derive(Clone)]
struct Member {
    barrier: String,
    state: MemberState,
    map: String,
    cell: String,
    arrived_at: Option<Instant>,
    last_error: String,
    level: i32,
    progress_key: String,
    progress_since: Option<Instant>,
    stuck_reported: bool,
}

#[derive(Default)]
struct Barrier {
    generation: u64,
    released_generation: u64,
    arrivals: HashMap<String, u64>, // member name -> generation arrived for
    /// Arrivals counted at the last release, so the GUI does not show a
    /// misleading 0/5 after the barrier has already released.
    released_count: usize,
}

struct Group {
    party_size: usize,
    members: HashMap<String, Member>,
    barriers: HashMap<String, Barrier>,
}

fn registry() -> &'static Mutex<HashMap<String, Group>> {
    static REGISTRY: OnceLock<Mutex<HashMap<String, Group>>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(HashMap::new()))
}

fn group_mut<'a>(
    groups: &'a mut HashMap<String, Group>,
    group: &str,
    party_size: usize,
) -> &'a mut Group {
    let g = groups.entry(group.to_string()).or_insert_with(|| Group {
        party_size: party_size.clamp(1, MAX_PARTY_SIZE),
        members: HashMap::new(),
        barriers: HashMap::new(),
    });
    if party_size > 0 {
        g.party_size = party_size.clamp(1, MAX_PARTY_SIZE);
    }
    g
}

/// Registers `member` as arrived at `barrier` and returns the generation it
/// must wait for. Call once when the script reaches `CmdPartySync`, then
/// [`poll`] until released.
pub fn arrive(
    group: &str,
    barrier: &str,
    member: &str,
    party_size: usize,
    map: &str,
    cell: &str,
) -> u64 {
    let mut groups = registry().lock();
    let g = group_mut(&mut groups, group, party_size);
    let b = g.barriers.entry(barrier.to_string()).or_insert_with(|| Barrier {
        generation: 1,
        released_generation: 0,
        arrivals: HashMap::new(),
        released_count: 0,
    });
    let generation = b.generation;
    b.arrivals.insert(member.to_string(), generation);
    let prev = g.members.get(member).cloned();
    g.members.insert(
        member.to_string(),
        Member {
            barrier: barrier.to_string(),
            state: MemberState::Waiting,
            map: map.to_string(),
            cell: cell.to_string(),
            arrived_at: Some(Instant::now()),
            last_error: String::new(),
            level: prev.as_ref().map(|m| m.level).unwrap_or(0),
            progress_key: prev.as_ref().map(|m| m.progress_key.clone()).unwrap_or_default(),
            progress_since: prev.as_ref().and_then(|m| m.progress_since),
            stuck_reported: false,
        },
    );
    generation
}

/// Polls a barrier. Updates the member's map/cell and connection state, and
/// releases the barrier when every expected member has arrived (and, when
/// `require_same_map_cell`, all stand on the same map and cell).
#[allow(clippy::too_many_arguments)]
pub fn poll(
    group: &str,
    barrier: &str,
    member: &str,
    generation: u64,
    party_size: usize,
    map: &str,
    cell: &str,
    logged_in: bool,
    require_same_map_cell: bool,
) -> PollOutcome {
    let mut groups = registry().lock();
    // A GUI reset (or any registry loss) must not strand accounts that are
    // already blocked at a barrier: recreate the group/barrier and count
    // this member as arrived again instead of waiting forever on a
    // barrier that no longer exists.
    let g = group_mut(&mut groups, group, party_size);
    if !g.barriers.contains_key(barrier) {
        let mut b = Barrier {
            generation: generation.max(1),
            released_generation: generation.saturating_sub(1),
            arrivals: HashMap::new(),
            released_count: 0,
        };
        b.arrivals.insert(member.to_string(), b.generation);
        g.barriers.insert(barrier.to_string(), b);
        let e = g.members.entry(member.to_string()).or_insert_with(|| Member {
            barrier: barrier.to_string(),
            state: MemberState::Waiting,
            map: map.to_string(),
            cell: cell.to_string(),
            arrived_at: Some(Instant::now()),
            last_error: String::new(),
            level: 0,
            progress_key: String::new(),
            progress_since: None,
            stuck_reported: false,
        });
        e.barrier = barrier.to_string();
        e.state = MemberState::Waiting;
        if e.arrived_at.is_none() {
            e.arrived_at = Some(Instant::now());
        }
    }
    if let Some(m) = g.members.get_mut(member) {
        if !map.is_empty() {
            m.map = map.to_string();
        }
        if !cell.is_empty() {
            m.cell = cell.to_string();
        }
        if logged_in {
            if m.state == MemberState::Disconnected {
                m.state = MemberState::Waiting;
                m.last_error.clear();
            }
        } else if m.state == MemberState::Waiting {
            m.state = MemberState::Disconnected;
            m.last_error = "disconnect saat grup menunggu".to_string();
        }
    }
    let expected = g.party_size;
    let Some(b) = g.barriers.get_mut(barrier) else {
        return PollOutcome::Waiting {
            arrived: 0,
            expected,
            mismatched: Vec::new(),
        };
    };
    // Re-register arrival if it was lost (reset) while we kept polling.
    if generation > b.released_generation && !b.arrivals.contains_key(member) {
        b.arrivals.insert(member.to_string(), b.generation);
    }
    if generation <= b.released_generation {
        if let Some(m) = g.members.get_mut(member) {
            m.state = MemberState::Released;
            m.arrived_at = None;
        }
        return PollOutcome::Released;
    }
    // Only members still present and logged in count toward release; a
    // disconnected member holds the group instead of being skipped.
    let present: Vec<String> = b
        .arrivals
        .iter()
        .filter(|(name, arrived_gen)| {
            **arrived_gen == b.generation
                && g.members
                    .get(*name)
                    .is_some_and(|m| m.state == MemberState::Waiting)
        })
        .map(|(name, _)| name.clone())
        .collect();
    let arrived = present.len();

    let mut mismatched = Vec::new();
    if require_same_map_cell && arrived > 1 {
        // Reference position: the majority map/cell among present members,
        // so one stray member is reported instead of the whole group.
        let mut counts: HashMap<(String, String), usize> = HashMap::new();
        for name in &present {
            if let Some(m) = g.members.get(name)
                && !m.map.is_empty()
            {
                *counts
                    .entry((m.map.to_lowercase(), m.cell.to_lowercase()))
                    .or_insert(0) += 1;
            }
        }
        let reference = counts.into_iter().max_by_key(|(_, n)| *n).map(|(pos, _)| pos);
        if let Some((ref_map, ref_cell)) = reference {
            for name in &present {
                if let Some(m) = g.members.get(name)
                    && (m.map.to_lowercase() != ref_map || m.cell.to_lowercase() != ref_cell)
                {
                    mismatched.push(name.clone());
                }
            }
        }
    }

    if arrived >= expected && mismatched.is_empty() {
        b.released_count = arrived;
        b.released_generation = b.generation;
        b.generation += 1;
        b.arrivals.clear();
        for name in &present {
            if let Some(m) = g.members.get_mut(name) {
                m.state = MemberState::Released;
                m.arrived_at = None;
                m.last_error.clear();
            }
        }
        return PollOutcome::Released;
    }
    PollOutcome::Waiting {
        arrived,
        expected,
        mismatched,
    }
}

/// Withdraws a member from its barrier (bot stopped). The group keeps
/// waiting; the member shows as stopped/disconnected in the GUI instead of
/// the barrier silently counting it as done.
pub fn withdraw(group: &str, barrier: &str, member: &str, reason: &str) {
    let mut groups = registry().lock();
    if let Some(g) = groups.get_mut(group) {
        if let Some(b) = g.barriers.get_mut(barrier) {
            b.arrivals.remove(member);
        }
        if let Some(m) = g.members.get_mut(member) {
            m.state = MemberState::Stopped;
            m.arrived_at = None;
            m.last_error = reason.to_string();
        }
    }
}

/// Records a member error (e.g. barrier timeout) without releasing it.
pub fn set_error(group: &str, member: &str, error: &str) {
    let mut groups = registry().lock();
    if let Some(g) = groups.get_mut(group)
        && let Some(m) = g.members.get_mut(member)
    {
        m.last_error = error.to_string();
    }
}

/// Manually releases a barrier from the GUI. Waiting members proceed; a
/// member that arrives later waits at the next generation, visibly.
pub fn force_release(group: &str, barrier: &str) {
    let mut groups = registry().lock();
    if let Some(g) = groups.get_mut(group)
        && let Some(b) = g.barriers.get_mut(barrier)
    {
        b.released_count = b.arrivals.len();
        b.released_generation = b.generation;
        b.generation += 1;
        b.arrivals.clear();
    }
}

/// Drops a whole group (GUI reset button).
pub fn reset_group(group: &str) {
    registry().lock().remove(group);
}

/// Snapshot of every group for GUI monitoring.
pub fn snapshot() -> Vec<GroupSnapshot> {
    let groups = registry().lock();
    let mut out: Vec<GroupSnapshot> = groups
        .iter()
        .map(|(name, g)| {
            let mut members: Vec<MemberSnapshot> = g
                .members
                .iter()
                .map(|(member_name, m)| MemberSnapshot {
                    name: member_name.clone(),
                    barrier: m.barrier.clone(),
                    state: m.state,
                    map: m.map.clone(),
                    cell: m.cell.clone(),
                    waiting_secs: m.arrived_at.map(|t| t.elapsed().as_secs()).unwrap_or(0),
                    last_error: m.last_error.clone(),
                    level: m.level,
                })
                .collect();
            members.sort_by(|a, b| a.name.cmp(&b.name));
            let mut barriers: Vec<BarrierSnapshot> = g
                .barriers
                .iter()
                .map(|(barrier_name, b)| BarrierSnapshot {
                    name: barrier_name.clone(),
                    generation: b.generation,
                    arrived: {
                        let current = b
                            .arrivals
                            .values()
                            .filter(|arrived_gen| **arrived_gen == b.generation)
                            .count();
                        if current > 0 { current } else { b.released_count }
                    },
                    expected: g.party_size,
                    mismatched: Vec::new(),
                })
                .collect();
            barriers.sort_by(|a, b| a.name.cmp(&b.name));
            GroupSnapshot {
                name: name.clone(),
                party_size: g.party_size,
                members,
                barriers,
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    /// Simulates one dummy engine: arrive, then poll until released or told
    /// to stop. Returns true when released by the barrier.
    fn dummy_engine(
        group: &'static str,
        member: &'static str,
        delay_ms: u64,
        stop: Arc<AtomicBool>,
        logged_in: Arc<AtomicBool>,
    ) -> std::thread::JoinHandle<bool> {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(delay_ms));
            let generation = arrive(group, "fase-1", member, 5, "battleon", "Enter");
            loop {
                if stop.load(Ordering::Acquire) {
                    withdraw(group, "fase-1", member, "bot dihentikan pengguna");
                    return false;
                }
                match poll(
                    group,
                    "fase-1",
                    member,
                    generation,
                    5,
                    "battleon",
                    "Enter",
                    logged_in.load(Ordering::Acquire),
                    true,
                ) {
                    PollOutcome::Released => return true,
                    PollOutcome::Waiting { .. } => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
            }
        })
    }

    #[test]
    fn five_dummy_engines_release_together() {
        let group = "test-five-together";
        reset_group(group);
        let stop = Arc::new(AtomicBool::new(false));
        let logged = Arc::new(AtomicBool::new(true));
        let handles: Vec<_> = (0..5)
            .map(|i| {
                let member: &'static str = Box::leak(format!("akun-{i}").into_boxed_str());
                dummy_engine(group, member, i * 40, stop.clone(), logged.clone())
            })
            .collect();
        for h in handles {
            assert!(h.join().unwrap(), "every dummy engine must be released");
        }
        let snap = snapshot();
        let g = snap.iter().find(|g| g.name == group).unwrap();
        assert_eq!(g.members.len(), 5);
        assert!(g.members.iter().all(|m| m.state == MemberState::Released));
        reset_group(group);
    }

    #[test]
    fn slow_member_holds_the_group() {
        let group = "test-slow-member";
        reset_group(group);
        let stop = Arc::new(AtomicBool::new(false));
        let logged = Arc::new(AtomicBool::new(true));
        let mut handles: Vec<_> = (0..4)
            .map(|i| {
                let member: &'static str = Box::leak(format!("cepat-{i}").into_boxed_str());
                dummy_engine(group, member, 0, stop.clone(), logged.clone())
            })
            .collect();
        std::thread::sleep(Duration::from_millis(200));
        // Four arrived, fifth has not: nobody may be released yet.
        let snap = snapshot();
        let g = snap.iter().find(|g| g.name == group).unwrap();
        assert_eq!(g.barriers[0].arrived, 4);
        assert_eq!(g.barriers[0].expected, 5);
        assert!(g.members.iter().all(|m| m.state == MemberState::Waiting));
        handles.push(dummy_engine(group, "lambat", 0, stop.clone(), logged.clone()));
        for h in handles {
            assert!(h.join().unwrap());
        }
        reset_group(group);
    }

    #[test]
    fn disconnect_and_stop_hold_the_group_until_force_release() {
        let group = "test-disconnect";
        reset_group(group);
        let stop = Arc::new(AtomicBool::new(false));
        let logged = Arc::new(AtomicBool::new(true));
        let mut handles: Vec<_> = (0..4)
            .map(|i| {
                let member: &'static str = Box::leak(format!("member-{i}").into_boxed_str());
                dummy_engine(group, member, 0, stop.clone(), logged.clone())
            })
            .collect();
        // Fifth member arrives disconnected: group must wait, not skip it.
        let fifth_stop = Arc::new(AtomicBool::new(false));
        let fifth_logged = Arc::new(AtomicBool::new(false));
        handles.push(dummy_engine(
            group,
            "member-4",
            0,
            fifth_stop.clone(),
            fifth_logged.clone(),
        ));
        std::thread::sleep(Duration::from_millis(400));
        fifth_stop.store(true, Ordering::Release);
        std::thread::sleep(Duration::from_millis(400));
        let snap = snapshot();
        let g = snap.iter().find(|g| g.name == group).unwrap();
        let stopped = g.members.iter().find(|m| m.name == "member-4").unwrap();
        assert_eq!(stopped.state, MemberState::Stopped);
        assert!(!stopped.last_error.is_empty());
        assert!(
            g.members
                .iter()
                .filter(|m| m.name != "member-4")
                .all(|m| m.state == MemberState::Waiting),
            "group must keep waiting, not run ahead"
        );
        // Manual force release from the GUI lets the remaining four proceed.
        force_release(group, "fase-1");
        let results: Vec<bool> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert_eq!(results.iter().filter(|r| **r).count(), 4);
        reset_group(group);
    }

    #[test]
    fn lagging_member_location_for_help_join() {
        let group = "test-help-join";
        reset_group(group);
        // Fresh account still farming phase 1; others already at next barrier.
        arrive(group, "sebelum-fase-01", "fresh", 5, "shadowbattleon", "Enter");
        publish_location("fresh", "shadowbattleon", "r2", true);
        for i in 0..4 {
            arrive(group, "sebelum-fase-02", &format!("mid-{i}"), 5, "battleon", "Enter");
        }
        let (name, map, cell) =
            lagging_member_location(group, "sebelum-fase-02", "mid-0").unwrap();
        assert_eq!(name, "fresh");
        assert_eq!(map, "shadowbattleon");
        assert_eq!(cell, "r2");
        reset_group(group);
    }

    #[test]
    fn snapshot_after_release_is_not_zero_of_five() {
        let group = "test-snapshot-released";
        reset_group(group);
        let mut generation = 0;
        for i in 0..5 {
            generation = arrive(group, "sebelum-fase-01", &format!("akun-{i}"), 5, "battleon", "Enter");
        }
        match poll(group, "sebelum-fase-01", "akun-4", generation, 5, "battleon", "Enter", true, false) {
            PollOutcome::Released => {}
            PollOutcome::Waiting { .. } => panic!("full barrier must release"),
        }
        let snap = snapshot();
        let g = snap.iter().find(|g| g.name == group).unwrap();
        assert_eq!(g.barriers[0].arrived, 5, "released barrier must not read 0/5");
        reset_group(group);
    }

    #[test]
    fn mixed_levels_help_fresh_first() {
        // Dummy mixed party: fresh + mid still on phase 01, endgame
        // accounts already waiting at the next barrier.
        let group = "test-mixed-levels";
        reset_group(group);
        arrive(group, "sebelum-fase-01", "fresh", 5, "shadowbattleon", "Enter");
        publish_progress("fresh", "shadowbattleon", "Enter", true, 20, 100, 50, 0);
        arrive(group, "sebelum-fase-01", "mid", 5, "shadowbattleon", "Cut1");
        publish_progress("mid", "shadowbattleon", "Cut1", true, 50, 100, 50, 0);
        // Exact mixed levels from the field report: helpers 78/78/90
        // must not run off to their own leveling map; they help 20, then 50.
        for (i, level) in [78, 78, 90].iter().enumerate() {
            arrive(group, "leveling-75", &format!("end-{i}"), 5, "battleon", "Enter");
            publish_progress(&format!("end-{i}"), "battleon", "Enter", true, *level, 100, 50, 0);
        }
        let (name, map, cell) = lagging_member_location(group, "leveling-75", "end-0").unwrap();
        assert_eq!(name, "fresh", "fresh account is helped first");
        assert_eq!(map, "shadowbattleon");
        assert_eq!(cell, "Enter");
        // Peers on the same barrier are never help targets.
        assert!(lagging_member_location(group, "sebelum-fase-01", "fresh").is_none()
            || lagging_member_location(group, "sebelum-fase-01", "fresh").unwrap().0 != "mid");
        reset_group(group);
    }

    #[test]
    fn plugin_register_member_snapshot_levels() {
        let group = "test-plugin-register";
        reset_group(group);
        for (name, level) in [("fresh",20),("mid",50),("a",78),("b",78),("end",90)] {
            register_member(group, name, 5, "shadowbattleon", "Enter", level);
        }
        let snap = snapshot();
        let g = snap.iter().find(|g| g.name == group).unwrap();
        assert_eq!(g.members.len(), 5);
        assert_eq!(g.members.iter().map(|m| m.level).min(), Some(20));
        assert_eq!(g.members.iter().map(|m| m.level).max(), Some(90));
        reset_group(group);
    }


    #[test]
    fn field_condition_three_waiting_two_lagging_all_visible() {
        // Exact 2026-12-18 field condition: acct-90 90, acct-78a 78, acct-78b 78
        // arrived at barrier leveling-75 and waited at buyhouse/Enter;
        // acct-50 50 and acct-20 20 were still farming shadowbattleon and were
        // missing from the group log, so help-join never fired.
        let group = "test-field-leveling75";
        reset_group(group);
        // Heartbeat registration (runner) makes lagging accounts visible
        // before they ever reach a barrier.
        register_member(group, "acct-20", 5, "shadowbattleon", "Enter", 20);
        register_member(group, "acct-50", 5, "shadowbattleon", "Enter", 50);
        for (name, level) in [("acct-90", 90), ("acct-78a", 78), ("acct-78b", 78)] {
            register_member(group, name, 5, "buyhouse", "Enter", level);
            arrive(group, "leveling-75", name, 5, "buyhouse", "Enter");
            publish_progress(name, "buyhouse", "Enter", true, level, 100, 50, 0);
        }
        let snap = snapshot();
        let g = snap.iter().find(|g| g.name == group).unwrap();
        assert_eq!(g.members.len(), 5, "group log must show all five accounts");
        assert_eq!(g.barriers[0].arrived, 3);
        assert_eq!(g.barriers[0].expected, 5);
        let (name, map, cell) =
            lagging_member_location(group, "leveling-75", "acct-90").unwrap();
        assert_eq!(name, "acct-20", "fresh account helped first");
        assert_eq!(map, "shadowbattleon");
        assert!(should_help_join("buyhouse", "Enter", &map, &cell));
        assert!(!should_help_join("shadowbattleon", "Enter", &map, &cell));
        reset_group(group);
    }

    #[test]
    fn poll_rearrives_after_group_reset() {
        let group = "test-reset-rearrive";
        reset_group(group);
        let generation = arrive(group, "leveling-75", "acct-90", 5, "buyhouse", "Enter");
        reset_group(group);
        match poll(group, "leveling-75", "acct-90", generation, 5, "buyhouse", "Enter", true, false) {
            PollOutcome::Waiting { arrived, expected, .. } => {
                assert_eq!(arrived, 1, "member counts as arrived again after reset");
                assert_eq!(expected, 5);
            }
            PollOutcome::Released => panic!("must keep waiting for the other four"),
        }
        let snap = snapshot();
        let g = snap.iter().find(|g| g.name == group).unwrap();
        assert_eq!(g.members.len(), 1);
        assert_eq!(g.barriers[0].arrived, 1);
        reset_group(group);
    }

    #[test]
    fn staggered_delay_stays_in_bounds() {
        for i in 0..50 {
            let d = staggered_delay(700, 400, &format!("akun-{i}"));
            assert!((700..=1100).contains(&d), "delay {d} out of bounds");
        }
        assert_eq!(staggered_delay(700, 0, "akun"), 700);
    }

    #[test]
    fn map_cell_mismatch_holds_until_together() {
        let group = "test-mismatch";
        reset_group(group);
        for i in 0..4 {
            arrive(group, "fase-1", &format!("akun-{i}"), 5, "battleon", "Enter");
        }
        let generation = arrive(group, "fase-1", "akun-4", 5, "yulgar", "Enter");
        match poll(group, "fase-1", "akun-4", generation, 5, "yulgar", "Enter", true, true) {
            PollOutcome::Waiting { mismatched, .. } => {
                assert_eq!(mismatched, vec!["akun-4".to_string()]);
            }
            PollOutcome::Released => panic!("mismatched member must hold the barrier"),
        }
        // Member moves to the group's map/cell: barrier releases.
        match poll(group, "fase-1", "akun-4", generation, 5, "battleon", "Enter", true, true) {
            PollOutcome::Released => {}
            PollOutcome::Waiting { .. } => panic!("together again must release"),
        }
        reset_group(group);
    }
}

/// Registers (or refreshes) a member in a group without a barrier.
/// Used by the Lua party plugin: every tab publishes itself so other tabs
/// can see level/map/cell and decide who to help, even before any
/// `CmdPartySync` barrier has been reached.
pub fn register_member(group: &str, member: &str, party_size: usize, map: &str, cell: &str, level: i32) {
    if member.trim().is_empty() { return; }
    let mut groups = registry().lock();
    let g = group_mut(&mut groups, group, party_size);
    let e = g.members.entry(member.to_string()).or_insert_with(|| Member {
        barrier: String::new(), state: MemberState::Released,
        map: String::new(), cell: String::new(), arrived_at: None,
        last_error: String::new(), level: 0, progress_key: String::new(),
        progress_since: None, stuck_reported: false,
    });
    if !map.is_empty() { e.map = map.to_string(); }
    if !cell.is_empty() { e.cell = cell.to_string(); }
    if level > 0 { e.level = level; }
    // Heartbeat registration comes from a running bot: a member previously
    // marked stopped/disconnected is alive again and must be visible as a
    // lagging/help target instead of being filtered out forever.
    if matches!(e.state, MemberState::Stopped | MemberState::Disconnected)
        && !map.is_empty()
    {
        e.state = MemberState::Released;
        e.last_error.clear();
    }
}

/// Pure help-join decision, unit-tested with the exact field condition:
/// a waiting helper must (re)join the lagging member whenever it is not
/// already standing on that member's map/cell.
pub fn should_help_join(
    current_map: &str,
    current_cell: &str,
    lagging_map: &str,
    lagging_cell: &str,
) -> bool {
    !lagging_map.is_empty()
        && (current_map.to_lowercase() != lagging_map.to_lowercase()
            || (!lagging_cell.is_empty()
                && current_cell.to_lowercase() != lagging_cell.to_lowercase()))
}

/// Heartbeat from the runner loop: keeps a registered member's last known
/// map/cell fresh in the GUI even while it is still farming a phase, so a
/// finished account (and the user) can see where a lagging member is.
pub fn publish_location(member: &str, map: &str, cell: &str, logged_in: bool) {
    publish_progress(member, map, cell, logged_in, 0, 0, 0, 0);
}

/// Seconds without any observable progress before a running member is
/// reported stuck in the Party window instead of looping silently.
pub const STUCK_AFTER_SECS: u64 = 120;

/// Heartbeat with progress watchdog: map/cell/level/HP/MP/gold unchanged
/// for [`STUCK_AFTER_SECS`] while running means the account is stuck
/// (no monster in cell, failed cell move, blank item loop, ...). The
/// reason is written to the member status the GUI shows and copies.
#[allow(clippy::too_many_arguments)]
pub fn publish_progress(
    member: &str,
    map: &str,
    cell: &str,
    logged_in: bool,
    level: i32,
    hp: i32,
    mp: i32,
    gold: i64,
) {
    if member.trim().is_empty() {
        return;
    }
    let mut groups = registry().lock();
    for g in groups.values_mut() {
        if let Some(m) = g.members.get_mut(member) {
            if !map.is_empty() {
                m.map = map.to_string();
            }
            if !cell.is_empty() {
                m.cell = cell.to_string();
            }
            if level > 0 {
                m.level = level;
            }
            if !logged_in && m.state == MemberState::Waiting {
                m.state = MemberState::Disconnected;
            }
            let key = format!("{}/{}/L{level}/hp{hp}/mp{mp}/g{gold}", m.map, m.cell);
            if key != m.progress_key {
                m.progress_key = key;
                m.progress_since = Some(Instant::now());
                if m.stuck_reported {
                    m.stuck_reported = false;
                    m.last_error.clear();
                }
            } else if m.state == MemberState::Released
                && !m.stuck_reported
                && m.progress_since
                    .is_some_and(|t| t.elapsed().as_secs() >= STUCK_AFTER_SECS)
            {
                m.stuck_reported = true;
                m.last_error = format!(
                    "stuck: tidak ada progres {STUCK_AFTER_SECS} dtk di {}/{} level {} (cek monster di cell / pindah cell / item kosong)",
                    m.map, m.cell, m.level
                );
            }
        }
    }
}

/// Last known location of a group member that has not arrived at `barrier`
/// yet, for help-join: a finished account joins the lagging member instead
/// of waiting idle. Priority is fresh, then mid, then endgame accounts;
/// the barrier order in the script already encodes that progression.
pub fn lagging_member_location(group: &str, barrier: &str, exclude: &str) -> Option<(String, String, String)> {
    let groups = registry().lock();
    let g = groups.get(group)?;
    let arrived: Vec<&String> = g
        .barriers
        .get(barrier)
        .map(|b| b.arrivals.keys().collect())
        .unwrap_or_default();
    // Only members still on an earlier barrier are lagging; members on
    // this same barrier are peers, not help targets. Among lagging
    // members the lowest level wins: fresh first, then mid, then endgame.
    g.members
        .iter()
        .filter(|(name, m)| {
            name.as_str() != exclude
                && !arrived.contains(name)
                && m.barrier != barrier
                && !m.map.is_empty()
                && m.state != MemberState::Stopped
        })
        .min_by_key(|(_, m)| if m.level > 0 { m.level } else { i32::MAX })
        .map(|(name, m)| (name.clone(), m.map.clone(), m.cell.clone()))
}

/// Anti-spam rate limiting for party progression. Five accounts must not
/// fire quest/join requests at the AQW server in the same instant, so the
/// runner adds a base delay plus small random jitter between commands, and
/// a longer delay before quest/join requests, whenever the account belongs
/// to a party group. Defaults are conservative; the GUI Party window lets
/// the user adjust them.
static COMMAND_DELAY_MS: AtomicU64 = AtomicU64::new(700);
static REQUEST_DELAY_MS: AtomicU64 = AtomicU64::new(1500);
static JITTER_MS: AtomicU64 = AtomicU64::new(400);

pub fn command_delay_ms() -> u64 { COMMAND_DELAY_MS.load(Ordering::Acquire) }
pub fn request_delay_ms() -> u64 { REQUEST_DELAY_MS.load(Ordering::Acquire) }
pub fn jitter_ms() -> u64 { JITTER_MS.load(Ordering::Acquire) }
pub fn set_delays(command_ms: u64, request_ms: u64, jitter: u64) {
    COMMAND_DELAY_MS.store(command_ms.min(10_000), Ordering::Release);
    REQUEST_DELAY_MS.store(request_ms.min(30_000), Ordering::Release);
    JITTER_MS.store(jitter.min(5_000), Ordering::Release);
}

/// True when `member` belongs to any party group.
pub fn is_member(member: &str) -> bool {
    if member.trim().is_empty() { return false; }
    registry().lock().values().any(|g| g.members.contains_key(member))
}

/// Base delay plus jitter in `[base, base + jitter]`, seeded by member name
/// and wall-clock nanos so five accounts released together still stagger
/// their next requests instead of firing simultaneously.
pub fn staggered_delay(base_ms: u64, jitter: u64, member: &str) -> u64 {
    if jitter == 0 { return base_ms; }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64)
        .unwrap_or(0);
    let mut hash = nanos ^ 0x9e3779b97f4a7c15u64;
    for b in member.bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    base_ms + (hash % (jitter + 1))
}

/// Sets the status note for a member in whichever group it belongs to
/// (used for "waiting anti-spam delay" in the GUI).
pub fn set_member_note(member: &str, note: &str) {
    let mut groups = registry().lock();
    for g in groups.values_mut() {
        if let Some(m) = g.members.get_mut(member) {
            m.last_error = note.to_string();
        }
    }
}
