//! Background agent UI event channel and state synchronization loop.

use crate::{CenterViewMode, Message, diff, platform, tools};
use freya::prelude::*;
use freya::terminal::TerminalHandle;
use std::collections::HashSet;
use std::path::PathBuf;

/// Events emitted by background agent turns to update UI state on the main runtime.
pub(crate) enum AgentUiEvent {
    Chunk {
        ai_idx: usize,
        text: String,
    },
    Diff(diff::PendingDiff),
    Done {
        ai_idx: usize,
        result: Result<(String, Vec<diff::PendingDiff>), String>,
    },
}

/// Freya UI state handles updated by [`spawn_agent_ui_event_loop`].
pub(crate) struct AgentUiEventHandles {
    pub messages: State<Vec<Message>>,
    pub pending_diffs: State<Vec<diff::PendingDiff>>,
    pub center_view_mode: State<CenterViewMode>,
    pub is_generating: State<bool>,
    pub chat_scroll: ScrollController,
    pub user_scrolled_up: State<bool>,
    pub current_dir: State<PathBuf>,
    pub expanded_dirs: State<HashSet<PathBuf>>,
    pub terminal_for_sync: Option<TerminalHandle>,
}

/// Spawns the async UI listener task and returns the sender used by agent turns.
pub(crate) fn spawn_agent_ui_event_loop(
    handles: AgentUiEventHandles,
) -> tokio::sync::mpsc::UnboundedSender<AgentUiEvent> {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<AgentUiEvent>();
    let (
        mut messages_ev,
        mut pending_diffs_ev,
        mut center_view_ev,
        mut is_generating_ev,
        mut chat_scroll_ev,
        user_scrolled_ev,
        mut current_dir_ev,
        mut expanded_dirs_ev,
    ) = (
        handles.messages,
        handles.pending_diffs,
        handles.center_view_mode,
        handles.is_generating,
        handles.chat_scroll,
        handles.user_scrolled_up,
        handles.current_dir,
        handles.expanded_dirs,
    );
    let terminal_for_sync = handles.terminal_for_sync;
    let mut chunk_cnt = 0usize;

    spawn(async move {
        while let Some(ev) = rx.recv().await {
            match ev {
                AgentUiEvent::Chunk { ai_idx, text } => {
                    if let Some(msg) = messages_ev.write().get_mut(ai_idx) {
                        msg.content.push_str(&text);
                    }
                    chunk_cnt += 1;
                    if (chunk_cnt.is_multiple_of(5) || text.contains('\n'))
                        && !*user_scrolled_ev.read()
                    {
                        chat_scroll_ev.scroll_to(ScrollPosition::End, Direction::Vertical);
                    }
                }
                AgentUiEvent::Diff(diff) => {
                    let diff_path = PathBuf::from(&diff.path);
                    let cur_root = current_dir_ev.peek().clone();
                    if !diff_path.starts_with(&cur_root)
                        && let Some(new_root) = tools::infer_project_root_from_path(&diff_path)
                        && new_root != cur_root
                    {
                        expanded_dirs_ev.write().clear();
                        *current_dir_ev.write() = new_root.clone();
                        if let Some(ref term) = terminal_for_sync {
                            let cmd = platform::cd_command(&new_root);
                            let _ = term.write(cmd.as_bytes());
                        }
                    }
                    if diff.old_content != diff.new_content {
                        diff::upsert_diff(&mut pending_diffs_ev.write(), diff);
                        *center_view_ev.write() = CenterViewMode::Diff;
                        chat_scroll_ev.scroll_to(ScrollPosition::End, Direction::Vertical);
                    }
                }
                AgentUiEvent::Done { ai_idx, result } => {
                    *is_generating_ev.write() = false;
                    match result {
                        Ok((final_response, new_diffs)) => {
                            let real_diffs: Vec<_> = new_diffs
                                .into_iter()
                                .filter(|d| d.old_content != d.new_content)
                                .collect();
                            if !real_diffs.is_empty() {
                                for d in real_diffs {
                                    diff::upsert_diff(&mut pending_diffs_ev.write(), d);
                                }
                                *center_view_ev.write() = CenterViewMode::Diff;
                            }
                            if let Some(msg) = messages_ev.write().get_mut(ai_idx) {
                                msg.content = final_response;
                            }
                        }
                        Err(friendly) => {
                            if let Some(msg) = messages_ev.write().get_mut(ai_idx) {
                                if msg.content.trim().is_empty() {
                                    msg.content =
                                        format!("⚠️ **Erreur lors de l'appel :**\n\n{}", friendly);
                                } else {
                                    msg.content.push_str(&format!(
                                        "\n\n⚠️ **Erreur lors de l'appel :**\n\n{}",
                                        friendly
                                    ));
                                }
                            }
                        }
                    }
                    if !*user_scrolled_ev.read() {
                        chat_scroll_ev.scroll_to(ScrollPosition::End, Direction::Vertical);
                    }
                }
            }
        }
    });

    tx
}
