use crate::models::{TrafficHistoryPayload, TrafficPoint, TrafficSnapshot};
use crate::storage::atomic_write;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs;
use std::path::Path;

const MAX_LIVE_SAMPLES: usize = 90;       // 90 seconds (1s resolution)
const MAX_MINUTE_BUCKETS: usize = 360;    // 6 hours (60s buckets)
const MAX_TEN_MIN_BUCKETS: usize = 1008;  // 7 days (600s buckets)

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct Bucket {
    bucket_start: i64,
    sum_down_bps: u128,
    sum_up_bps: u128,
    samples: u64,
}

impl Bucket {
    fn to_point(&self) -> TrafficPoint {
        let div = self.samples.max(1) as u128;
        TrafficPoint {
            timestamp: self.bucket_start,
            down_bps: (self.sum_down_bps / div) as u64,
            up_bps: (self.sum_up_bps / div) as u64,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatsStore {
    pub total_down_bytes: u64,
    pub total_up_bytes: u64,
    #[serde(skip)]
    pub session_down_bytes: u64,
    #[serde(skip)]
    pub session_up_bytes: u64,
    #[serde(skip)]
    pub current_down_bps: u64,
    #[serde(skip)]
    pub current_up_bps: u64,
    #[serde(skip)]
    pub active_connections: u32,
    #[serde(skip)]
    live: VecDeque<TrafficPoint>,
    minute_buckets: VecDeque<Bucket>,
    ten_min_buckets: VecDeque<Bucket>,
    #[serde(skip)]
    last_saved_ts: i64,
}

impl StatsStore {
    pub fn load(path: &Path) -> Self {
        if let Ok(text) = fs::read_to_string(path) {
            if let Ok(store) = serde_json::from_str::<StatsStore>(&text) {
                return store;
            }
        }
        Self::default()
    }

    pub fn save(&mut self, path: &Path) {
        self.last_saved_ts = chrono::Utc::now().timestamp();
        if let Ok(bytes) = serde_json::to_vec(self) {
            let _ = atomic_write(path, &bytes);
        }
    }

    pub fn save_if_due(&mut self, path: &Path) {
        let now = chrono::Utc::now().timestamp();
        if now - self.last_saved_ts >= 30 {
            self.save(path);
        }
    }

    pub fn reset_session(&mut self) {
        self.session_down_bytes = 0;
        self.session_up_bytes = 0;
        self.current_down_bps = 0;
        self.current_up_bps = 0;
        self.active_connections = 0;
    }

    pub fn reset_all(&mut self, path: &Path) {
        self.total_down_bytes = 0;
        self.total_up_bytes = 0;
        self.session_down_bytes = 0;
        self.session_up_bytes = 0;
        self.current_down_bps = 0;
        self.current_up_bps = 0;
        self.live.clear();
        self.minute_buckets.clear();
        self.ten_min_buckets.clear();
        self.save(path);
    }

    /// Record a genuine 1-second traffic measurement from the active VPN core.
    pub fn record_sample(
        &mut self,
        down_bps: u64,
        up_bps: u64,
        active_connections: u32,
    ) -> TrafficSnapshot {
        let now = chrono::Utc::now().timestamp();
        self.current_down_bps = down_bps;
        self.current_up_bps = up_bps;
        self.active_connections = active_connections;
        self.session_down_bytes = self.session_down_bytes.saturating_add(down_bps);
        self.session_up_bytes = self.session_up_bytes.saturating_add(up_bps);
        self.total_down_bytes = self.total_down_bytes.saturating_add(down_bps);
        self.total_up_bytes = self.total_up_bytes.saturating_add(up_bps);

        self.live.push_back(TrafficPoint {
            timestamp: now,
            down_bps,
            up_bps,
        });
        while self.live.len() > MAX_LIVE_SAMPLES {
            self.live.pop_front();
        }

        // Minute bucket (60s)
        let min_key = now - (now % 60);
        Self::push_bucket(
            &mut self.minute_buckets,
            min_key,
            down_bps,
            up_bps,
            MAX_MINUTE_BUCKETS,
        );

        // 10-minute bucket (600s)
        let ten_key = now - (now % 600);
        Self::push_bucket(
            &mut self.ten_min_buckets,
            ten_key,
            down_bps,
            up_bps,
            MAX_TEN_MIN_BUCKETS,
        );

        self.snapshot()
    }

    fn push_bucket(
        queue: &mut VecDeque<Bucket>,
        key: i64,
        down_bps: u64,
        up_bps: u64,
        max_len: usize,
    ) {
        if let Some(last) = queue.back_mut() {
            if last.bucket_start == key {
                last.sum_down_bps += down_bps as u128;
                last.sum_up_bps += up_bps as u128;
                last.samples += 1;
                return;
            }
        }
        queue.push_back(Bucket {
            bucket_start: key,
            sum_down_bps: down_bps as u128,
            sum_up_bps: up_bps as u128,
            samples: 1,
        });
        while queue.len() > max_len {
            queue.pop_front();
        }
    }

    pub fn snapshot(&self) -> TrafficSnapshot {
        TrafficSnapshot {
            down_bps: self.current_down_bps,
            up_bps: self.current_up_bps,
            session_down_bytes: self.session_down_bytes,
            session_up_bytes: self.session_up_bytes,
            total_down_bytes: self.total_down_bytes,
            total_up_bytes: self.total_up_bytes,
            active_connections: self.active_connections,
            timestamp: chrono::Utc::now().timestamp(),
        }
    }

    pub fn history(&self, range: &str) -> TrafficHistoryPayload {
        let now = chrono::Utc::now().timestamp();
        let points = match range {
            "live" => self.live.iter().cloned().collect(),
            "1h" => {
                let cutoff = now - 3600;
                self.minute_buckets
                    .iter()
                    .filter(|b| b.bucket_start >= cutoff)
                    .map(Bucket::to_point)
                    .collect()
            }
            "6h" => {
                let cutoff = now - 6 * 3600;
                self.minute_buckets
                    .iter()
                    .filter(|b| b.bucket_start >= cutoff)
                    .map(Bucket::to_point)
                    .collect()
            }
            "24h" => {
                let cutoff = now - 24 * 3600;
                self.ten_min_buckets
                    .iter()
                    .filter(|b| b.bucket_start >= cutoff)
                    .map(Bucket::to_point)
                    .collect()
            }
            "7d" => {
                let cutoff = now - 7 * 24 * 3600;
                self.ten_min_buckets
                    .iter()
                    .filter(|b| b.bucket_start >= cutoff)
                    .map(Bucket::to_point)
                    .collect()
            }
            _ => self.live.iter().cloned().collect(),
        };

        TrafficHistoryPayload {
            range: range.to_string(),
            points,
            total_down_bytes: self.total_down_bytes,
            total_up_bytes: self.total_up_bytes,
        }
    }
}
