//! Реакции GPUI на действия пользователя: navigation.
use super::super::RootView;
use super::super::Tab;
use gpui_kit::*;

impl RootView {
    pub(crate) fn on_navigate(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if self.state.installation_visible() {
            return;
        }
        self.tab = tab;
        self.refresh_and_notify(cx);
    }
}
