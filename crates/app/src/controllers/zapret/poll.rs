//! Результаты workers и восстановление работы после установки.

use super::{ZapretController, ZapretUpdate};
use crate::controllers::job::JobPoll;

impl ZapretController {
    pub fn poll(&mut self) {
        self.is_running();

        let checked = self.check_job.poll();
        if self.progress.is_none() {
            match checked {
                JobPoll::Done(Ok(Some(tag))) => {
                    self.log.add(crate::i18n::tr_args(
                        "zapret-update-available",
                        &[("version", tag.clone().into())],
                    ));
                    self.update_state = ZapretUpdate::Available(tag);
                }
                JobPoll::Done(Ok(None)) => self.update_state = ZapretUpdate::Idle,
                JobPoll::Done(Err(e)) => {
                    self.log.add(crate::i18n::tr_args(
                        "zapret-update-check-error",
                        &[("error", e.to_string().into())],
                    ));
                }
                JobPoll::Lost | JobPoll::Pending => {}
            }
        }

        match self.job.poll() {
            JobPoll::Done(Ok(tag)) => {
                self.log.add(crate::i18n::tr_args(
                    "zapret-installed",
                    &[("version", tag.to_string().into())],
                ));
                self.update_state = ZapretUpdate::Done(tag);
                self.reload_strategies();
                if std::mem::take(&mut self.restart_after) {
                    self.start();
                }
            }
            JobPoll::Done(Err(e)) => {
                self.log.add(crate::i18n::tr_args(
                    "install-error",
                    &[("error", e.to_string().into())],
                ));
                self.update_state = ZapretUpdate::Failed(e);
                if std::mem::take(&mut self.restart_after) {
                    self.start();
                }
            }
            JobPoll::Lost => {
                self.log.add(crate::i18n::tr("install-worker-interrupted"));
                self.update_state =
                    ZapretUpdate::Failed(crate::i18n::tr("install-worker-interrupted"));
                if std::mem::take(&mut self.restart_after) {
                    self.start();
                }
            }
            JobPoll::Pending => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use z_core::{install_progress::InstallProgress, log::Log, settings::Settings};

    fn controller() -> ZapretController {
        let path =
            std::env::temp_dir().join(format!("zui-zapret-controller-test-{}", std::process::id()));
        ZapretController::new(&path, &Settings::default(), Log::new())
    }

    fn finish(controller: &mut ZapretController) {
        for _ in 0..500 {
            controller.poll();
            if !controller.job.busy() && !controller.check_job.busy() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("installer did not finish");
    }

    #[test]
    fn completed_installation_survives_a_late_check_until_acknowledged() {
        let mut controller = controller();
        controller.progress = Some(InstallProgress::default());
        controller.update_state = ZapretUpdate::Updating;
        controller
            .check_job
            .spawn(|| Ok(Some("obsolete-check".into())));
        controller.job.spawn(|| Ok("new-version".into()));
        finish(&mut controller);
        assert!(matches!(&controller.update_state, ZapretUpdate::Done(v) if v == "new-version"));
        assert!(controller.progress.is_some());
        assert!(!controller.wanted_running);
        controller.dismiss_update();
        assert!(controller.progress.is_none());
        assert!(matches!(controller.update_state, ZapretUpdate::Idle));
    }

    #[test]
    fn install_error_and_failed_resume_remain_available_to_the_screen() {
        let mut controller = controller();
        controller.progress = Some(InstallProgress::default());
        controller.restart_after = true;
        // No installed strategies: resuming fails without starting any external process.
        controller.job.spawn(|| Err("archive rejected".into()));
        finish(&mut controller);
        assert!(
            matches!(&controller.update_state, ZapretUpdate::Failed(e) if e == "archive rejected")
        );
        assert!(controller.last_error.is_some());
        assert!(!controller.restart_after);
        assert!(controller.progress.is_some());
    }

    #[test]
    fn interrupted_worker_releases_busy_state_but_keeps_error_visible() {
        let mut controller = controller();
        controller.progress = Some(InstallProgress::default());
        controller
            .job
            .spawn(|| panic!("simulated installer failure"));
        controller.dismiss_update();
        assert!(controller.progress.is_some());
        finish(&mut controller);
        assert!(!controller.installing());
        assert!(matches!(controller.update_state, ZapretUpdate::Failed(_)));
        assert!(controller.progress.is_some());
    }
}
