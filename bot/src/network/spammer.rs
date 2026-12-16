//! Packet Spammer sending queued Server/Client packets directly through `CaptureProxy`.

use crate::capture::CaptureProxy;
use crate::log::LogBuffer;
use crate::state::GameState;
use parking_lot::Mutex;
use std::collections::HashMap;
use parking_lot::RwLock;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

pub const MIN_SPAMMER_DELAY_MS: u64 = 200;

#[derive(Clone, Debug)]
pub struct QueuedPacket {
    pub packet: String,
    pub to_client: bool,
}

pub struct PacketSpammer {
    running: Arc<AtomicBool>,
    delay_ms: Arc<AtomicU64>,
    packets: Arc<RwLock<Vec<QueuedPacket>>>,
}

impl Default for PacketSpammer {
    fn default() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            delay_ms: Arc::new(AtomicU64::new(1000)),
            packets: Arc::new(RwLock::new(Vec::new())),
        }
    }
}

impl PacketSpammer {
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn delay_ms(&self) -> u64 {
        self.delay_ms.load(Ordering::Relaxed)
    }

    pub fn set_delay_ms(&self, ms: u64) {
        self.delay_ms
            .store(ms.max(MIN_SPAMMER_DELAY_MS), Ordering::Relaxed);
    }

    pub fn set_packets(&self, list: Vec<String>) {
        let queued = list
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .map(|packet| QueuedPacket {
                packet,
                to_client: false,
            })
            .collect();
        *self.packets.write() = queued;
    }

    pub fn set_queued_packets(&self, list: Vec<QueuedPacket>) {
        *self.packets.write() = list
            .into_iter()
            .filter_map(|mut q| {
                let trimmed = q.packet.trim().to_string();
                if trimmed.is_empty() {
                    None
                } else {
                    q.packet = trimmed;
                    Some(q)
                }
            })
            .collect();
    }

    pub fn start(&self, capture: Arc<CaptureProxy>, logs: Arc<LogBuffer>) {
        if self.running.swap(true, Ordering::AcqRel) {
            return;
        }
        let running = self.running.clone();
        let delay_ms = self.delay_ms.clone();
        let packets = self.packets.clone();
        std::thread::Builder::new()
            .name("grimlite-spammer".into())
            .spawn(move || {
                logs.push_debug("Packet Spammer started");
                let mut idx = 0usize;
                while running.load(Ordering::Acquire) {
                    let next = {
                        let list = packets.read();
                        if list.is_empty() {
                            None
                        } else {
                            let item = list[idx % list.len()].clone();
                            idx = idx.wrapping_add(1);
                            Some(item)
                        }
                    };
                    if let Some(q) = next {
                        let res = if q.to_client {
                            capture.send_to_client(&q.packet)
                        } else {
                            capture.send_to_server(&q.packet)
                        };
                        if let Err(e) = res {
                            logs.push_debug(format!("[Spammer] {e}"));
                        }
                    }
                    let wait = delay_ms.load(Ordering::Relaxed).max(MIN_SPAMMER_DELAY_MS);
                    let mut slept = 0u64;
                    while slept < wait && running.load(Ordering::Acquire) {
                        let step = (wait - slept).min(50);
                        std::thread::sleep(Duration::from_millis(step));
                        slept += step;
                    }
                }
                logs.push_debug("Packet Spammer stopped");
            })
            .ok();
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::Release);
    }
}

/// Registry of classic `CmdBackgroundPacket` repeaters, keyed by script label.
/// Each task re-sends its packet every `delay_ms` until stopped by label,
/// replaced by a newer task with the same label, or the bot stops running.
#[derive(Default)]
pub struct BackgroundPacketTasks {
    tasks: Mutex<HashMap<String, Arc<AtomicBool>>>,
}

impl BackgroundPacketTasks {
    pub fn start(
        &self,
        label: &str,
        packet: String,
        delay_ms: u64,
        capture: Arc<CaptureProxy>,
        state: Arc<GameState>,
        logs: Arc<LogBuffer>,
        bot_running: Arc<AtomicBool>,
    ) {
        self.stop(label);
        let alive = Arc::new(AtomicBool::new(true));
        self.tasks
            .lock()
            .insert(label.to_string(), alive.clone());
        // Floor avoids a packet flood from a script delay of 0; classic scripts use 500 ms.
        let wait = delay_ms.max(50);
        let label = label.to_string();
        let _ = std::thread::Builder::new()
            .name("grimlite-bg-packet".into())
            .spawn(move || {
                while alive.load(Ordering::Acquire) && bot_running.load(Ordering::Acquire) {
                    let snap = state.snapshot();
                    let room_id = state.room_id().to_string();
                    let text = crate::commands::misc::clean_packet_text(&packet)
                        .replace("{ROOM_ID}", &room_id)
                        .replace("{ROOM_NUMBER}", &room_id)
                        .replace("PLAYERNAME", &snap.username)
                        .replace("{GETMAP}", &snap.map);
                    if let Err(e) = capture.send_to_server(&text) {
                        logs.push_debug(format!("[BackgroundPacket {label}] {e}"));
                        break;
                    }
                    let mut slept = 0u64;
                    while slept < wait
                        && alive.load(Ordering::Acquire)
                        && bot_running.load(Ordering::Acquire)
                    {
                        let step = (wait - slept).min(50);
                        std::thread::sleep(Duration::from_millis(step));
                        slept += step;
                    }
                }
            });
    }

    pub fn stop(&self, label: &str) {
        if let Some(alive) = self.tasks.lock().remove(label) {
            alive.store(false, Ordering::Release);
        }
    }

    pub fn stop_all(&self) {
        for (_, alive) in self.tasks.lock().drain() {
            alive.store(false, Ordering::Release);
        }
    }

    pub fn active_labels(&self) -> Vec<String> {
        let mut labels: Vec<String> = self.tasks.lock().keys().cloned().collect();
        labels.sort();
        labels
    }
}
