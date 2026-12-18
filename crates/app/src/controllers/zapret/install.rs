//! Фоновые задачи установки и обновления.

use super::{ZapretController, ZapretUpdate};
use z_core::install_progress::InstallProgress;

impl ZapretController {
    pub fn installed(&self) -> bool {
        z_core::zapret::install::is_installed(&self.runtime_dir)
    }

    pub fn installing(&self) -> bool {
        self.job.busy()
    }

    pub fn will_resume(&self) -> bool {
        self.restart_after
    }

    pub fn install(&mut self) {
        if self.installing() || self.locked || self.is_running() {
            return;
        }
        self.run_install(false);
    }

    /// При запуске следим за уже идущей задачей, а не запускаем вторую такую же проверку.
    pub fn checking_update(&self) -> bool {
        self.check_job.busy()
    }

    pub fn check_update(&mut self) {
        if self.check_job.busy()
            || self.installing()
            || self.progress.is_some()
            || !self.installed()
        {
            return;
        }
        let dir = self.runtime_dir.clone();
        self.check_job.spawn(move || {
            z_core::zapret::install::update_available(&dir).map_err(|e| format!("{e:#}"))
        });
    }

    pub fn update(&mut self) {
        let retry = self.install_upgrade && matches!(self.update_state, ZapretUpdate::Failed(_));
        if (!matches!(self.update_state, ZapretUpdate::Available(_)) && !retry)
            || self.installing()
            || self.locked
        {
            return;
        }
        self.restart_after = self.is_running();
        // winws.exe и WinDivert64.sys заняты, пока процесс жив
        self.stop();
        if self.zapret.pid.is_some() {
            self.restart_after = false;
            self.progress = Some(InstallProgress::default());
            self.install_upgrade = true;
            self.update_state = ZapretUpdate::Failed(self.status.to_string());
            return;
        }
        self.update_state = ZapretUpdate::Updating;
        self.run_install(true);
    }

    pub fn dismiss_update(&mut self) {
        if !self.installing() {
            self.update_state = ZapretUpdate::Idle;
            self.progress = None;
        }
    }

    pub fn retry_install(&mut self) {
        if !matches!(self.update_state, ZapretUpdate::Failed(_)) {
            return;
        }
        if self.install_upgrade {
            self.update();
        } else {
            self.install();
        }
    }

    pub(super) fn run_install(&mut self, upgrade: bool) {
        if self.installing() {
            return;
        }
        let log = self.log.clone();
        let dir = self.runtime_dir.clone();
        let progress = InstallProgress::default();
        self.progress = Some(progress.clone());
        self.install_upgrade = upgrade;
        self.update_state = ZapretUpdate::Updating;
        self.job.spawn(move || {
            let push = |m: &str| log.add(format!("[install] {m}"));
            let result = if upgrade {
                z_core::zapret::install::update_with_progress(&dir, &push, &progress)
            } else {
                z_core::zapret::install::install_with_progress(&dir, &push, &progress)
            };
            result.map_err(|e| format!("{e:#}"))
        });
    }
}
