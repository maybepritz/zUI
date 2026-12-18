//! Dedicated update screens: zUI owns the window; Zapret retains the application sidebar.
use crate::{
    components::{install_visual, palette, tone},
    controllers::{update::UpdateState, zapret::ZapretUpdate},
    i18n::{tr, tr_args},
    root::{RootView, view_data::ViewData},
    state::AppState,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    assets::IconName as LucideIcon,
    component::{button::*, scroll::ScrollableElement as _, *},
    *,
};
use z_core::install_progress::{InstallSnapshot, InstallStage};

fn stage_index(stage: InstallStage) -> usize {
    match stage {
        InstallStage::Preparing | InstallStage::Downloading => 0,
        InstallStage::Verifying => 1,
        InstallStage::Installing => 2,
    }
}

fn stage_text(stage: InstallStage) -> String {
    tr(match stage {
        InstallStage::Preparing => "install-stage-preparing",
        InstallStage::Downloading => "install-stage-downloading",
        InstallStage::Verifying => "install-stage-verifying",
        InstallStage::Installing => "install-stage-installing",
    })
}

fn megabytes(bytes: u64, language: &str) -> String {
    let value = format!("{:.1}", bytes as f64 / 1_048_576.);
    if language.starts_with("ru") {
        value.replace('.', ",")
    } else {
        value
    }
}

fn transfer(snapshot: InstallSnapshot, state: &AppState) -> String {
    let received = megabytes(snapshot.received, state.settings.language.code());
    match snapshot.total {
        Some(total) => tr_args(
            "install-transfer",
            &[
                ("received", received.into()),
                (
                    "total",
                    megabytes(total, state.settings.language.code()).into(),
                ),
            ],
        ),
        None => tr_args("install-transfer-unknown", &[("received", received.into())]),
    }
}

fn steps(stage: InstallStage, done: bool, cx: &App) -> Div {
    [
        "install-step-download",
        "install-step-verify",
        "install-step-install",
    ]
    .into_iter()
    .enumerate()
    .fold(div().h_flex().w_full().gap_3(), |row, (index, key)| {
        let complete = done || index < stage_index(stage);
        let current = !done && index == stage_index(stage);
        let mark = div()
            .flex()
            .items_center()
            .justify_center()
            .size_5()
            .flex_shrink_0()
            .rounded_full()
            .border_1()
            .border_color(if current {
                palette::muted()
            } else {
                palette::hairline()
            })
            .text_xs()
            .font_family(tone::MONO)
            .when(complete, |d| {
                d.border_color(transparent_black())
                    .bg(tone::ok(cx).opacity(0.12))
                    .text_color(tone::ok(cx))
            })
            .child(if complete {
                Icon::new(LucideIcon::Check).size_3().into_any_element()
            } else {
                div().child((index + 1).to_string()).into_any_element()
            });
        row.child(
            div()
                .h_flex()
                .flex_1()
                .gap_2()
                .items_center()
                .text_xs()
                .text_color(if current {
                    cx.theme().foreground
                } else {
                    palette::muted()
                })
                .child(mark)
                .child(tr(key)),
        )
    })
}

pub(crate) fn render(
    state: &AppState,
    data: &ViewData,
    details: bool,
    animate: bool,
    cx: &mut Context<RootView>,
) -> AnyElement {
    let app = state.update.progress.is_some();
    let busy = if app {
        state.update.installing()
    } else {
        state.zapret.installing()
    };
    let (version, error) = if app {
        match &state.update.state {
            UpdateState::Done(version) => (Some(version.as_str()), None),
            UpdateState::Failed(error) => (None, Some(error.as_str())),
            _ => (None, None),
        }
    } else {
        match &state.zapret.update_state {
            ZapretUpdate::Done(version) => (Some(version.as_str()), None),
            ZapretUpdate::Failed(error) => (None, Some(error.as_str())),
            _ => (None, None),
        }
    };
    let done = version.is_some();
    let failed = error.is_some();
    let snapshot = data.install.unwrap_or_default();
    let ink = cx.theme().foreground;
    let muted = cx.theme().muted_foreground;
    let animate = animate && busy;
    let time = install_visual::time(animate);
    let accent = if failed {
        tone::error(cx)
    } else if done {
        tone::ok(cx)
    } else {
        ink
    };
    let title = tr(if failed {
        "install-failed-title"
    } else if app {
        if done {
            "install-app-ready"
        } else {
            "install-app-title"
        }
    } else if done {
        "install-zapret-ready"
    } else if state.zapret.install_upgrade {
        "install-zapret-title"
    } else {
        "install-zapret-first-title"
    });
    let subtitle = tr(if failed {
        "install-failed-hint"
    } else if app {
        if done {
            "install-app-ready-hint"
        } else {
            "install-app-hint"
        }
    } else if done {
        "install-zapret-ready-hint"
    } else {
        "install-zapret-hint"
    });
    let phase = if done {
        tr("install-complete")
    } else if failed {
        tr("install-failed-status")
    } else {
        stage_text(snapshot.stage)
    };

    let logo = div()
        .size_16()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .when(done || failed, |tile| {
            tile.rounded(px(16.))
                .bg(palette::color(palette::ramp().card))
        })
        .child(if done || failed {
            Icon::new(if failed {
                LucideIcon::TriangleAlert
            } else {
                LucideIcon::Check
            })
            .size(px(28.))
            .text_color(accent)
            .into_any_element()
        } else {
            crate::components::logo::logo(rems(4.)).into_any_element()
        });
    let signal = div()
        .relative()
        .w_full()
        .h(px(96.))
        .flex()
        .justify_center()
        .items_center()
        .when(busy, |d| {
            d.child(
                install_visual::signal(time, palette::muted().opacity(0.45))
                    .absolute()
                    .size_full(),
            )
        })
        .child(logo);
    let percent = if done {
        Some(100)
    } else if failed {
        snapshot
            .total
            .filter(|&total| total > 0)
            .map(|total| (snapshot.received as u128 * 100 / total as u128).min(100) as u64)
    } else {
        snapshot.percent()
    };
    let transfer_text = if done {
        tr_args(
            "install-version",
            &[("version", version.unwrap_or_default().to_owned().into())],
        )
    } else if failed {
        tr("install-see-details")
    } else if snapshot.stage == InstallStage::Downloading {
        transfer(snapshot, state)
    } else {
        tr(match snapshot.stage {
            InstallStage::Preparing => "install-preparing-hint",
            InstallStage::Verifying => "install-verifying-hint",
            _ => "install-installing-hint",
        })
    };
    let speed = snapshot.bytes_per_second.filter(|_| busy).map(|speed| {
        tr_args(
            "install-speed",
            &[(
                "speed",
                megabytes(speed, state.settings.language.code()).into(),
            )],
        )
    });
    let progress = div()
        .v_flex()
        .gap_2()
        .w_full()
        .child(
            div()
                .h_flex()
                .justify_between()
                .gap_3()
                .text_sm()
                .mb_1()
                .child(phase)
                .children(
                    percent
                        .filter(|_| !failed)
                        .map(|percent| div().font_family(tone::MONO).child(format!("{percent}%"))),
                ),
        )
        .child(
            install_visual::bar(
                percent,
                time,
                animate,
                accent,
                palette::color(palette::ramp().raised),
            )
            .w_full()
            .h(px(4.)),
        )
        .child(
            div()
                .h_flex()
                .flex_wrap()
                .justify_between()
                .gap_2()
                .text_xs()
                .font_family(tone::MONO)
                .text_color(palette::muted())
                .child(transfer_text)
                .children(speed),
        );
    let mut content = div()
        .v_flex()
        .w_full()
        .max_w(px(400.))
        .gap_6()
        .child(signal)
        .child(
            div()
                .v_flex()
                .gap_3()
                .text_center()
                .child(
                    div()
                        .text_size(px(28.))
                        .line_height(relative(1.2))
                        .font_weight(FontWeight::MEDIUM)
                        .child(title),
                )
                .child(div().text_sm().text_color(muted).child(subtitle)),
        )
        .child(div().mt_2().child(progress))
        .when(!failed, |d| d.child(steps(snapshot.stage, done, cx)));

    if !app {
        let (key, detail, color) = if busy && state.zapret.will_resume() {
            (
                "install-bypass-paused",
                "install-bypass-resume",
                tone::warning(cx),
            )
        } else if data.zapret_running {
            (
                "install-bypass-running",
                "install-bypass-strategy",
                tone::ok(cx),
            )
        } else if let Some(error) = state.zapret.last_error.as_ref().filter(|_| !busy) {
            content = content.child(
                div()
                    .text_sm()
                    .text_color(tone::error(cx))
                    .child(error.to_string()),
            );
            (
                "install-bypass-off",
                "install-bypass-check",
                tone::warning(cx),
            )
        } else {
            (
                "install-bypass-off",
                "install-bypass-manual",
                palette::muted(),
            )
        };
        content = content.child(
            div()
                .h_flex()
                .items_start()
                .gap_3()
                .p_4()
                .rounded(px(10.))
                .bg(palette::color(palette::ramp().card))
                .child(div().pt_1().child(tone::status_dot(color)))
                .child(
                    div()
                        .v_flex()
                        .gap_1()
                        .text_xs()
                        .child(div().font_weight(FontWeight::MEDIUM).child(tr(key)))
                        .child(div().text_color(muted).child(tr(detail))),
                ),
        );
    }
    if let Some(error) = &state.update.restart_error {
        content = content.child(
            div()
                .text_sm()
                .text_color(tone::error(cx))
                .child(error.clone()),
        );
    }
    if !busy {
        let mut actions = div().h_flex().flex_wrap().justify_center().gap_2();
        if failed {
            actions = actions
                .child(
                    Button::new("install-retry")
                        .primary()
                        .label(tr("install-retry"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if app {
                                this.on_install_update(cx);
                            } else {
                                this.on_retry_zapret_install(cx);
                            }
                        })),
                )
                .child(
                    Button::new("install-return")
                        .outline()
                        .label(tr(if !app && !data.zapret_installed {
                            "install-return"
                        } else {
                            "install-keep-version"
                        }))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if app {
                                this.on_dismiss_update(cx);
                            } else {
                                this.on_dismiss_zapret_update(cx);
                            }
                        })),
                );
        } else if app {
            actions = actions.child(
                Button::new("install-restart")
                    .primary()
                    .label(tr("install-restart"))
                    .on_click(cx.listener(|this, _, _, cx| this.on_restart(cx))),
            );
        } else {
            actions = actions.child(
                Button::new("install-done")
                    .primary()
                    .label(tr("install-done"))
                    .on_click(cx.listener(|this, _, _, cx| this.on_dismiss_zapret_update(cx))),
            );
        }
        content = content.child(actions);
    }
    content = content.child(
        div().flex().justify_center().child(
            Button::new("install-details")
                .ghost()
                .small()
                .icon(if details {
                    LucideIcon::ChevronDown
                } else {
                    LucideIcon::ChevronRight
                })
                .label(tr("install-details"))
                .on_click(cx.listener(|this, _, _, cx| this.on_install_details(cx))),
        ),
    );
    if details {
        let mut lines = vec![stage_text(snapshot.stage)];
        if snapshot.received > 0 {
            lines.push(transfer(snapshot, state));
        }
        if let Some(version) = version {
            lines.push(tr_args(
                "install-version",
                &[("version", version.to_owned().into())],
            ));
        }
        if let Some(error) = error {
            lines.push(error.to_owned());
        }
        content = content.child(
            div()
                .v_flex()
                .gap_2()
                .w_full()
                .p_4()
                .rounded(px(8.))
                .bg(palette::color(palette::ramp().deep))
                .text_xs()
                .font_family(tone::MONO)
                .text_color(muted)
                .children(lines.into_iter().map(|line| div().child(line))),
        );
    }
    let status = if done {
        tr("install-complete")
    } else if failed {
        tr("install-failed-status")
    } else {
        tr_args(
            "install-step-count",
            &[("step", (stage_index(snapshot.stage) + 1).into())],
        )
    };
    let footer = tr(if busy {
        "install-close-busy"
    } else if app && done {
        "install-restart-hint"
    } else if !app {
        "install-no-app-restart"
    } else {
        "install-failed-footer"
    });
    div()
        .v_flex()
        .size_full()
        .child(
            div()
                .h_flex()
                .flex_shrink_0()
                .justify_between()
                .gap_4()
                .px_6()
                .pt_6()
                .text_xs()
                .text_color(palette::muted())
                .child(tr(if app {
                    "install-app-context"
                } else {
                    "install-zapret-context"
                }))
                .child(status),
        )
        .child(
            div()
                .id("installation-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .v_flex()
                        .min_h_full()
                        .items_center()
                        .justify_center()
                        .px_6()
                        .py_8()
                        .child(content),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .px_6()
                .py_4()
                .text_xs()
                .text_center()
                .text_color(palette::muted())
                .child(footer),
        )
        .into_any_element()
}
