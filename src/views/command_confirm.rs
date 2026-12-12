//! Confirmation bar shown when the assistant wants to run a shell command.

use crate::tools::{PendingCommand, resolve_command, set_auto_approve};
use crate::views::ui::{self, Tone};
use freya::prelude::*;

/// A bottom bar asking the user to approve or reject a shell command proposed
/// by the assistant. It is shown while a request is pending and hides itself
/// once the request is resolved (driven by [`crate::tools::subscribe`]).
pub fn command_confirmation_bar(command: PendingCommand, colors: ColorsSheet) -> impl IntoElement {
    let accept_id = command.id.clone();
    let reject_id = command.id.clone();
    let always_id = command.id.clone();

    let on_accept = move |_| {
        let id = accept_id.clone();
        tokio::spawn(async move {
            let _ = resolve_command(&id, true).await;
        });
    };
    let on_reject = move |_| {
        let id = reject_id.clone();
        tokio::spawn(async move {
            let _ = resolve_command(&id, false).await;
        });
    };
    let on_always = move |_| {
        let id = always_id.clone();
        set_auto_approve(true);
        tokio::spawn(async move {
            let _ = resolve_command(&id, true).await;
        });
    };

    let mut command_box = rect()
        .width(Size::fill())
        .padding(Gaps::new(8., 12., 8., 12.))
        .background(colors.surface_tertiary)
        .corner_radius(6.)
        .content(Content::Flex)
        .spacing(4.)
        .child(ui::mono(
            format!("$ {}", command.command),
            12.5,
            colors.text_highlight,
        ));

    if let Some(cwd) = command.cwd.clone() {
        command_box = command_box.child(ui::mono(
            format!("cwd: {}", cwd),
            11.,
            colors.text_secondary,
        ));
    }

    rect()
        .width(Size::fill())
        .padding(Gaps::new(10., 14., 10., 14.))
        .background(colors.surface_primary)
        .border(Border::new().fill(colors.warning).width(BorderWidth {
            top: 2.,
            right: 0.,
            bottom: 0.,
            left: 0.,
        }))
        .content(Content::Flex)
        .spacing(8.)
        .child(
            ui::title(
                "⚠️ L'assistant demande à exécuter une commande — confirmation requise",
                &colors,
            )
            .font_size(13.),
        )
        .child(command_box)
        .child(
            ui::row(8.)
                .child(ui::btn_sm("✓ Exécuter", Tone::Success, &colors, on_accept))
                .child(ui::btn_sm("✗ Refuser", Tone::Danger, &colors, on_reject))
                .child(ui::btn_sm(
                    "⚡ Toujours autoriser (session)",
                    Tone::Neutral,
                    &colors,
                    on_always,
                )),
        )
}
