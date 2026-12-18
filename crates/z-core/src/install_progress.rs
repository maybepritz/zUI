//! A bounded snapshot shared by the installer and its UI. No log parsing or event queue.
use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InstallStage {
    #[default]
    Preparing,
    Downloading,
    Verifying,
    Installing,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct InstallSnapshot {
    pub stage: InstallStage,
    pub received: u64,
    pub total: Option<u64>,
    pub bytes_per_second: Option<u64>,
}

impl InstallSnapshot {
    /// Percent refers only to transferred bytes, never to verification or installation time.
    pub fn percent(&self) -> Option<u64> {
        (self.stage == InstallStage::Downloading)
            .then_some(self.total)
            .flatten()
            .filter(|&total| total > 0)
            .map(|total| (self.received as u128 * 100 / total as u128).min(100) as u64)
    }
}

#[derive(Default)]
struct State {
    snapshot: InstallSnapshot,
    download_started: Option<Instant>,
}

#[derive(Clone, Default)]
pub struct InstallProgress(Arc<Mutex<State>>);

impl InstallProgress {
    pub fn stage(&self, stage: InstallStage) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .snapshot
            .stage = stage;
    }

    pub fn download(&self, received: u64, total: Option<u64>) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        // A library may restart a download after a transient transport failure.
        if state.download_started.is_none() || received < state.snapshot.received {
            state.download_started = Some(Instant::now());
        }
        state.snapshot.stage = InstallStage::Downloading;
        state.snapshot.received = received;
        state.snapshot.total = total.filter(|&size| size > 0);
    }

    pub fn snapshot(&self) -> InstallSnapshot {
        let state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let mut snapshot = state.snapshot;
        snapshot.bytes_per_second = state.download_started.and_then(|started| {
            let seconds = started.elapsed().as_secs_f64();
            (seconds >= 0.5 && snapshot.stage == InstallStage::Downloading)
                .then(|| (snapshot.received as f64 / seconds) as u64)
        });
        snapshot
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentage_requires_a_known_download_size() {
        let progress = InstallProgress::default();
        progress.download(31, Some(50));
        assert_eq!(progress.snapshot().percent(), Some(62));
        progress.download(31, None);
        assert_eq!(progress.snapshot().percent(), None);
        progress.download(31, Some(0));
        assert_eq!(progress.snapshot().percent(), None);
        progress.download(u64::MAX, Some(u64::MAX));
        assert_eq!(progress.snapshot().percent(), Some(100));
        progress.stage(InstallStage::Verifying);
        assert_eq!(progress.snapshot().percent(), None);
        assert_eq!(progress.snapshot().received, u64::MAX);
    }

    #[test]
    fn worker_and_ui_share_one_snapshot_and_retries_start_fresh() {
        let progress = InstallProgress::default();
        let worker = progress.clone();
        std::thread::spawn(move || worker.download(500, Some(1000)))
            .join()
            .unwrap();
        assert_eq!(progress.snapshot().percent(), Some(50));
        progress.download(0, Some(1000));
        assert_eq!(progress.snapshot().percent(), Some(0));
        let retry = InstallProgress::default();
        assert_eq!(retry.snapshot().stage, InstallStage::Preparing);
        assert_eq!(retry.snapshot().received, 0);
    }
}
