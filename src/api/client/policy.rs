//! Turn intent analysis, tool selection and message hygiene for the agent loop.
//!
//! These helpers are pure or near-pure: they decide which tools to expose for a
//! given user prompt and keep the message history within the context budget.

use super::super::parser::parse_lenient_tool_args;
use super::super::types::{ChatMessage, FunctionCall, ToolCall};
use serde_json::Value;
use std::collections::BTreeMap;

/// Heuristics derived from the user prompt, system prompt and recent history,
/// used to decide which tools to expose to the model.
#[derive(Debug, Clone, Copy)]
pub struct TurnIntent {
    /// The specifications questions were already answered (skip `ask_spec_questions`).
    pub specs_already_answered: bool,
    /// The target project was pre-loaded automatically (dependencies resolved).
    pub project_preloaded: bool,
    /// The user explicitly asked for a terminal/shell command.
    pub wants_terminal_cmd: bool,
    /// The user referred to an existing folder/project.
    pub mentions_existing_folder: bool,
    /// The user asks to modify/fix/refactor/debug existing code (as opposed to
    /// creating a new project). Exploration tools are kept available and the
    /// read budget is widened so the model can actually see the code it edits.
    pub modification_intent: bool,
    /// The user specifically asks for an audit, review or inspection (OWASP, security, etc.).
    /// Mutating tools (`write_file`, `edit_file`) are disabled so the audit is answered directly
    /// in the chat without modifying or creating files on disk.
    pub audit_intent: bool,
    /// L'utilisateur valide ou confirme l'application d'un plan ou refactoring proposé au tour précédent
    /// (ex: « fais-le », « applique », « vazy », « go », « oui »). Les outils de re-scan (`list_directory`)
    /// sont désactivés pour aller directement à l'implémentation sans répéter l'exploration.
    pub applying_previous_plan: bool,
}

/// Extract the function name from a tool definition JSON value.
pub fn tool_name(tool: &Value) -> &str {
    tool.get("function")
        .and_then(|f| f.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or("")
}

/// Analyse the prompt to determine the tools that make sense for this turn.
pub fn analyze_intent(
    lower_prompt: &str,
    user_prompt: &str,
    system_prompt: &str,
    history: &[crate::Message],
) -> TurnIntent {
    let specs_already_answered = user_prompt.contains("[RÉPONSES AUX SPÉCIFICATIONS]")
        || lower_prompt.contains("fais au mieux")
        || history
            .iter()
            .rev()
            .take(4)
            .any(|m| m.content.contains("SPEC_QUESTIONS_JSON:"));
    let project_preloaded = system_prompt.contains("[PROJET CIBLE PRÉ-CHARGÉ AUTOMATIQUEMENT");
    let is_how_to_question = (lower_prompt.contains("comment ")
        || lower_prompt.contains("how to ")
        || lower_prompt.contains("how do i "))
        && !lower_prompt.contains("exécute")
        && !lower_prompt.contains("execute");
    let wants_terminal_cmd = !is_how_to_question
        && [
            "terminal", "bash", "commande", "npm ", "cargo ", "pip ", "pytest", "compile",
            "compil", "build", "lance ", "lancer", "exécute", "execute", "run ", "tester", "test ",
            "tests",
        ]
        .iter()
        .any(|k| lower_prompt.contains(k));
    let mentions_existing_folder = project_preloaded
        || user_prompt.contains('/')
        || user_prompt.contains('\\')
        || lower_prompt.contains("dans mon projet")
        || lower_prompt.contains("dans le dossier");

    // Verbs/keywords that signal an edit/repair/refactor request on existing code.
    let modification_intent = [
        "modifie",
        "modifier",
        "corrige",
        "corriger",
        "correction",
        "répare",
        "repare",
        "fixe",
        "fix ",
        "bug",
        "refactor",
        "ajoute",
        "ajouter",
        "change",
        "changer",
        "met à jour",
        "mets à jour",
        "update",
        "supprime",
        "supprimer",
        "renomme",
        "renommer",
        "debug",
        "débogue",
        "erreur",
        "ne fonctionne pas",
        "marche pas",
        "améliore",
        "améliorer",
        "optimise",
        "optimiser",
        "remplace",
        "remplacer",
    ]
    .iter()
    .any(|k| lower_prompt.contains(k));

    let is_explicit_audit = [
        "audit",
        "auditer",
        "revue",
        "analyser",
        "analyse",
        "inspecter",
        "inspection",
        "owasp",
        "security by design",
        "vulnérabilité",
        "vulnerabilite",
        "faille",
    ]
    .iter()
    .any(|k| lower_prompt.contains(k));

    let has_write_verb = [
        "corrige",
        "corriger",
        "modifie",
        "modifier",
        "créer",
        "creer",
        "ajoute",
        "ajouter",
        "implémente",
        "implemente",
    ]
    .iter()
    .any(|k| {
        if lower_prompt.contains(&format!("sans {}", k))
            || lower_prompt.contains(&format!("sans de {}", k))
        {
            return false;
        }
        lower_prompt.contains(k)
    });

    let is_continuation_phrase = [
        "vazy",
        "vas-y",
        "vas y",
        "fais-le",
        "fais le",
        "fait le",
        "fait-le",
        "applique",
        "appliquer",
        "go",
        "oui",
        "ok",
        "d'accord",
        "dac",
        "yes",
        "lance",
        "procède",
        "procede",
        "c'est parti",
    ]
    .iter()
    .any(|k| {
        let p = lower_prompt.trim();
        p == *k
            || p.starts_with(&format!("{} ", k))
            || p.starts_with(&format!("{},", k))
            || p.ends_with(&format!(" {}", k))
            || p.contains(&format!(" {}", k))
    });

    let last_ai_message = history.iter().rev().find(|m| m.role == crate::Role::AI);
    let last_ai_proposed_plan = last_ai_message
        .map(|m| {
            let c = m.content.to_lowercase();
            c.contains("souhaitez que j'applique")
                || c.contains("rapport de proposition")
                || c.contains("voulez-vous que")
                || c.contains("souhaitez-vous que")
                || c.contains("je migrerai alors")
                || c.contains("proposer un refactoring")
                || c.contains("garanties « sans casser")
                || c.contains("dites-moi si vous souhaitez")
                || c.contains("aucun fichier n'a été créé")
                || c.contains("aucun fichier n'a ete cree")
        })
        .unwrap_or(false);

    let applying_previous_plan = is_continuation_phrase && last_ai_proposed_plan;
    let effective_modification_intent = modification_intent || applying_previous_plan;

    let audit_intent = is_explicit_audit && !has_write_verb && !applying_previous_plan;

    TurnIntent {
        specs_already_answered,
        project_preloaded,
        wants_terminal_cmd,
        mentions_existing_folder,
        modification_intent: effective_modification_intent,
        audit_intent,
        applying_previous_plan,
    }
}

/// Filter the full tool list down to the tools relevant for this turn.
pub fn select_initial_tools(all: Vec<Value>, intent: &TurnIntent, spec_mode: bool) -> Vec<Value> {
    all.into_iter()
        .filter(|t| {
            let name = tool_name(t);
            if intent.audit_intent && matches!(name, "write_file" | "edit_file" | "write_plan") {
                return false;
            }
            if intent.applying_previous_plan && matches!(name, "list_directory" | "search_files") {
                // L'arborescence et les fichiers ont déjà été explorés et validés au tour précédent :
                // masquer `list_directory` et `search_files` force l'agent à passer directement
                // à l'implémentation (write_file/edit_file) sans re-scanner inutilement les dossiers.
                return false;
            }
            if (!spec_mode || intent.specs_already_answered) && name == "ask_spec_questions" {
                return false;
            }
            if intent.specs_already_answered && name == "write_plan" {
                return false;
            }
            if !intent.wants_terminal_cmd && name == "run_command" {
                return false;
            }
            // Les outils d'exploration (list_directory, search_files, read_file)
            // restent activés pour les autres cas.
            true
        })
        .collect()
}

/// Restrict the exposed tools once the exploration budget is exhausted, forcing
/// the model to move on to writing/editing.
pub fn active_tools_for_iteration(
    tools_payload: &[Value],
    allow_tools: bool,
    consecutive_read_turns: usize,
    total_read_calls: usize,
    _list_dir_calls: usize,
    max_read_turns: usize,
    max_total_read_calls: usize,
) -> Option<Vec<Value>> {
    if !allow_tools {
        return None;
    }
    let is_audit = tools_payload.iter().all(|t| {
        let n = tool_name(t);
        n != "write_file" && n != "edit_file"
    });
    if is_audit {
        return Some(tools_payload.to_vec());
    }
    if consecutive_read_turns >= max_read_turns || total_read_calls >= max_total_read_calls {
        Some(
            tools_payload
                .iter()
                .filter(|t| {
                    matches!(
                        tool_name(t),
                        "write_file"
                            | "write_plan"
                            | "edit_file"
                            | "ask_spec_questions"
                            | "verify_project"
                            | "update_tasks"
                    )
                })
                .cloned()
                .collect(),
        )
    } else {
        Some(tools_payload.to_vec())
    }
}

/// Truncate large tool outputs from older turns only when context grows large
/// (>= 128k chars / ~32k tokens), returning `true` if any output was truncated.
pub fn truncate_old_tool_outputs(messages: &mut [ChatMessage]) -> bool {
    let total_chars: usize = messages
        .iter()
        .map(|m| {
            m.content.as_deref().map(str::len).unwrap_or(0)
                + m.tool_calls
                    .as_ref()
                    .map(|tc| tc.iter().map(|c| c.function.arguments.len()).sum::<usize>())
                    .unwrap_or(0)
        })
        .sum();

    if total_chars < 128_000 {
        return false;
    }

    let total_msgs = messages.len();
    let mut truncated_any = false;
    if total_msgs > 12 {
        for msg in messages.iter_mut().take(total_msgs.saturating_sub(8)) {
            if msg.role == "tool"
                && let Some(content) = &mut msg.content
                && content.len() > 3000
            {
                *content = crate::tools::truncate_output(content, 60, 2500);
                truncated_any = true;
            }
        }
    }
    truncated_any
}

/// Turn the accumulated streaming tool-call fragments into clean [`ToolCall`]s.
pub fn finalize_tool_calls(
    tool_calls: &BTreeMap<usize, (String, String, String)>,
    iteration: usize,
) -> Vec<ToolCall> {
    let mut calls_vec = Vec::new();
    for (idx, (id, name, args)) in tool_calls.values().enumerate() {
        if name.trim().is_empty() {
            continue;
        }
        let call_id = if id.is_empty() || id == "0" || id == "call_0" {
            format!("call_{}_{}", iteration, idx)
        } else {
            id.clone()
        };
        let clean_args = if let Ok(val) = serde_json::from_str::<Value>(args) {
            val.to_string()
        } else {
            let repaired = parse_lenient_tool_args(args);
            let is_non_empty = repaired
                .as_object()
                .map(|o| !o.is_empty())
                .unwrap_or_else(|| repaired.is_array());
            if is_non_empty {
                repaired.to_string()
            } else if !args.trim().is_empty() {
                args.clone()
            } else {
                "{}".to_string()
            }
        };
        calls_vec.push(ToolCall {
            id: call_id,
            call_type: "function".to_string(),
            function: FunctionCall {
                name: name.clone(),
                arguments: clean_args,
            },
        });
    }
    calls_vec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modification_intent_detected_for_edits() {
        let prompt = "Corrige le bug dans le menu et modifie la couleur du bouton";
        let lower = prompt.to_lowercase();
        let intent = analyze_intent(&lower, prompt, "", &[]);
        assert!(intent.modification_intent);
    }

    #[test]
    fn creation_prompt_is_not_modification() {
        let prompt = "Crée une application de recettes dans un nouveau dossier";
        let lower = prompt.to_lowercase();
        let intent = analyze_intent(&lower, prompt, "", &[]);
        assert!(!intent.modification_intent);
    }

    #[test]
    fn modification_intent_keeps_read_file_tool() {
        let prompt = "corrige l'erreur";
        let lower = prompt.to_lowercase();
        let intent = analyze_intent(&lower, prompt, "", &[]);
        let selected = select_initial_tools(crate::tools::get_tool_definitions(), &intent, false);
        let names: Vec<&str> = selected.iter().map(tool_name).collect();
        assert!(names.contains(&"read_file"), "names: {:?}", names);
        assert!(names.contains(&"edit_file"), "names: {:?}", names);
    }

    #[test]
    fn continuation_approval_disables_list_directory() {
        let history = vec![crate::Message {
            role: crate::Role::AI,
            content: "Dites-moi si vous souhaitez que j'applique ce refactoring (je migrerai alors effectivement les fichiers)."
                .to_string(),
        }];
        let prompt = "vazy fait le";
        let lower = prompt.to_lowercase();
        let intent = analyze_intent(&lower, prompt, "", &history);
        assert!(intent.applying_previous_plan);
        assert!(intent.modification_intent);
        let selected = select_initial_tools(crate::tools::get_tool_definitions(), &intent, false);
        let names: Vec<&str> = selected.iter().map(tool_name).collect();
        assert!(
            !names.contains(&"list_directory"),
            "list_directory should be excluded"
        );
        assert!(
            !names.contains(&"search_files"),
            "search_files should be excluded"
        );
        assert!(
            names.contains(&"write_file"),
            "write_file should be available"
        );
        assert!(
            names.contains(&"edit_file"),
            "edit_file should be available"
        );
    }

    #[test]
    fn truncate_old_tool_outputs_preserves_files_under_128k_chars() {
        let content_2k = "x".repeat(2000);
        let mut msgs: Vec<ChatMessage> = (0..10)
            .map(|i| ChatMessage {
                role: if i == 1 { "tool" } else { "assistant" }.to_string(),
                content: Some(if i == 1 {
                    content_2k.clone()
                } else {
                    "ok".to_string()
                }),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            })
            .collect();

        let truncated = truncate_old_tool_outputs(&mut msgs);
        assert!(!truncated);
        assert_eq!(msgs[1].content.as_deref(), Some(content_2k.as_str()));
    }

    #[test]
    fn truncate_old_tool_outputs_truncates_when_over_128k_chars() {
        let large_tool = "line\n".repeat(1000); // 5000 chars (> 3000)
        let filler = "a".repeat(20_000);
        let mut msgs: Vec<ChatMessage> = (0..14)
            .map(|i| ChatMessage {
                role: if i == 1 { "tool" } else { "assistant" }.to_string(),
                content: Some(if i == 1 {
                    large_tool.clone()
                } else {
                    filler.clone()
                }),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            })
            .collect();

        let truncated = truncate_old_tool_outputs(&mut msgs);
        assert!(truncated);
        assert!(msgs[1].content.as_ref().unwrap().len() < large_tool.len());
    }

    #[test]
    fn how_to_question_excludes_run_command_while_action_keeps_it() {
        let how_to = "Dans mon projet Netcards, comment je lance le projet ?";
        let how_to_intent = analyze_intent(&how_to.to_lowercase(), how_to, "", &[]);
        assert!(!how_to_intent.wants_terminal_cmd);
        let how_to_tools =
            select_initial_tools(crate::tools::get_tool_definitions(), &how_to_intent, false);
        assert!(!how_to_tools.iter().any(|t| tool_name(t) == "run_command"));

        let action = "Lance les tests cargo test";
        let action_intent = analyze_intent(&action.to_lowercase(), action, "", &[]);
        assert!(action_intent.wants_terminal_cmd);
        let action_tools =
            select_initial_tools(crate::tools::get_tool_definitions(), &action_intent, false);
        assert!(action_tools.iter().any(|t| tool_name(t) == "run_command"));
    }
}
