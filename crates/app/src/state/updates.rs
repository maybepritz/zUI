//! Сценарии обновления, согласующие взаимоисключающие фоновые операции.
use super::AppState;

impl AppState {
    pub(crate) fn installation_busy(&self) -> bool {
        self.update.installing() || self.zapret.installing()
    }

    pub(crate) fn installation_visible(&self) -> bool {
        self.update.progress.is_some() || self.zapret.progress.is_some()
    }

    /// Обновление не должно заменять exe, пока работают эти задачи.
    pub(crate) fn install_update(&mut self) {
        if !self.diagnostics.busy() && !self.zapret.installing() && !self.telegram.installing() {
            self.update.install();
        }
    }

    pub(crate) fn update_zapret(&mut self, retry: bool) {
        if self.update.installing() || self.diagnostics.busy() {
            return;
        }
        if retry {
            self.zapret.retry_install();
        } else {
            self.zapret.update();
        }
    }
}
