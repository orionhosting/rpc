use gpui::*;
use tracing::warn;

use crate::commands::AppCommand;
use crate::config::{CURRENT_APP_VERSION, REPO_NAME, REPO_OWNER, REPO_URL};
use crate::ui::components::{button, labels, row, switch};
use crate::ui::AppUi;

impl AppUi {
    pub(in crate::ui) fn render_autolaunch_row(
        &mut self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let on = self.is_autolaunch;
        let toggle = switch("toggle-autolaunch", on).on_click(cx.listener(|this: &mut Self, _, _, cx| {
                if this.autolaunch_loading {
                    return;
                }
                this.autolaunch_loading = true;
                cx.notify();
                let target = !this.is_autolaunch;
                cx.spawn(async move |view: WeakEntity<AppUi>, cx: &mut AsyncApp| {
                    let result = cx
                        .background_executor()
                        .spawn(async move { crate::auto_launch::set_startup(target) })
                        .await;
                    let _ = view.update(cx, |this, cx| {
                        this.autolaunch_loading = false;
                        match result {
                            Ok(()) => this.is_autolaunch = target,
                            Err(error) => warn!("{error}"),
                        }
                        cx.notify();
                    });
                })
                .detach();
            }));

        row(
            labels(
                "Start with your computer",
                "Opens hidden, in the background",
            ),
            toggle,
        )
    }

    pub(in crate::ui) fn render_background_row(
        &mut self,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let toggle = switch("toggle-background", self.run_in_background).on_click(cx.listener(
            |this: &mut Self, _, _, cx| {
                let target = !this.run_in_background;
                match crate::settings::set_run_in_background(target) {
                    Ok(()) => this.run_in_background = target,
                    Err(error) => warn!("failed to save the settings: {error}"),
                }
                cx.notify();
            },
        ));

        row(
            labels("Run in background", "Keeps running when the window is closed"),
            toggle,
        )
    }

    pub(in crate::ui) fn render_update_row(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let detail = match (&self.update_version, self.update_failed) {
            (_, true) => "The update failed, try again".to_string(),
            (Some(version), _) => format!("v{version} is available"),
            (None, _) => "No update available".to_string(),
        };
        let action = self.update_version.is_some().then(|| {
            let label = if self.update_loading {
                "Updating..."
            } else {
                "Update"
            };
            button("trigger-update", label, true).on_click(cx.listener(
                |this: &mut Self, _, _, cx| {
                    if this.update_loading {
                        return;
                    }
                    this.update_loading = true;
                    this.update_failed = false;
                    cx.notify();
                    let _ = this.out_tx.send(AppCommand::ExecuteUpdate);
                },
            ))
        });

        row(
            labels(format!("Version {CURRENT_APP_VERSION}"), detail),
            div().children(action),
        )
    }

    pub(in crate::ui) fn render_github_row(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        row(
            labels("Source code", format!("{REPO_OWNER}/{REPO_NAME}")),
            button("github", "GitHub", false).on_click(cx.listener(|_, _, _, cx| {
                cx.open_url(REPO_URL);
            })),
        )
    }
}
