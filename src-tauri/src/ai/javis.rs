//! Lenh Tauri cua Hoi AI qua Javis (ADR-25, US-100..112). 13 lenh `javis_ask_*`, TAT CA chi cap o `capabilities/main.json`.
//!
//! - Khong lenh nao tra token. `javis_ask_set_token` chi nhan vao; moi DTO chi co `token_saved: bool`.
//! - Mo Cai dat (`get_config`, `status`) KHONG cham Keychain. Token chi doc luc gui, kiem tra ket noi, xac minh brain.
//! - Loi gui ra giao dien chi la MA. Luot hoi di qua `ai_ask`/`ai_retry`/`ai_cancel` (nhanh `provider=javis`).

use super::AiState;
use rlt_ai::javis_ask::{AskSettingsDto, AskStatusDto, TestConnectionDto, VerifyDto};
use tauri::State;

fn code<T>(r: rlt_ai::Result<T>) -> Result<T, String> {
    r.map_err(|e| e.code().to_string())
}

#[cfg(test)]
pub const JAVIS_ASK_COMMANDS: &[&str] = &[
    "javis_ask_get_config",
    "javis_ask_save_config",
    "javis_ask_set_token",
    "javis_ask_clear_token",
    "javis_ask_brain_save",
    "javis_ask_brain_remove",
    "javis_ask_brain_set_default",
    "javis_ask_test_connection",
    "javis_ask_status",
    "javis_ask_accept_consent",
    "javis_ask_revoke_consent",
    "javis_ask_verify_brain",
    "javis_ask_use_brain_anyway",
];

#[tauri::command]
pub async fn javis_ask_get_config(s: State<'_, AiState>) -> Result<AskSettingsDto, String> {
    code(s.svc.javis_get_config())
}

#[tauri::command]
pub async fn javis_ask_save_config(
    s: State<'_, AiState>,
    base_url: String,
    agent: Option<String>,
    project: Option<String>,
    default_brain_id: Option<i64>,
    lan_ack: bool,
) -> Result<(), String> {
    code(s.svc.javis_save_config(
        &base_url,
        agent.as_deref(),
        project.as_deref(),
        default_brain_id,
        lan_ack,
    ))
}

/// Chi nhan token vao Keychain. Khong co lenh doc lai.
#[tauri::command]
pub async fn javis_ask_set_token(
    s: State<'_, AiState>,
    token: String,
    acknowledged_all_brains: bool,
) -> Result<(), String> {
    code(s.svc.javis_set_token(&token, acknowledged_all_brains))
}

#[tauri::command]
pub async fn javis_ask_clear_token(s: State<'_, AiState>) -> Result<(), String> {
    code(s.svc.javis_clear_token())
}

#[tauri::command]
pub async fn javis_ask_brain_save(
    s: State<'_, AiState>,
    brain_id: Option<i64>,
    label: String,
    path: String,
) -> Result<i64, String> {
    code(s.svc.javis_brain_save(brain_id, &label, &path))
}

#[tauri::command]
pub async fn javis_ask_brain_remove(s: State<'_, AiState>, brain_id: i64) -> Result<(), String> {
    code(s.svc.javis_brain_remove(brain_id))
}

#[tauri::command]
pub async fn javis_ask_brain_set_default(
    s: State<'_, AiState>,
    brain_id: i64,
) -> Result<(), String> {
    code(s.svc.javis_brain_set_default(brain_id))
}

#[tauri::command]
pub async fn javis_ask_test_connection(s: State<'_, AiState>) -> Result<TestConnectionDto, String> {
    let svc = s.svc.clone();
    code(svc.javis_test_connection().await)
}

#[tauri::command]
pub async fn javis_ask_status(s: State<'_, AiState>) -> Result<AskStatusDto, String> {
    code(s.svc.javis_status())
}

#[tauri::command]
pub async fn javis_ask_accept_consent(
    s: State<'_, AiState>,
    kind: String,
    version: String,
) -> Result<(), String> {
    code(s.svc.javis_accept_consent(&kind, &version))
}

#[tauri::command]
pub async fn javis_ask_revoke_consent(s: State<'_, AiState>, kind: String) -> Result<(), String> {
    code(s.svc.javis_revoke_consent(&kind))
}

#[tauri::command]
pub async fn javis_ask_verify_brain(
    s: State<'_, AiState>,
    brain_id: i64,
    verify_consent_ack: bool,
) -> Result<VerifyDto, String> {
    let svc = s.svc.clone();
    code(svc.javis_verify_brain(brain_id, verify_consent_ack).await)
}

#[tauri::command]
pub async fn javis_ask_use_brain_anyway(
    s: State<'_, AiState>,
    brain_id: i64,
    server_path: String,
) -> Result<(), String> {
    code(s.svc.javis_use_brain_anyway(brain_id, &server_path))
}

#[cfg(test)]
mod tests {
    use super::JAVIS_ASK_COMMANDS;

    fn kebab(c: &str) -> String {
        format!("allow-{}", c.replace('_', "-"))
    }

    /// D-4 (Dev Lead): cua so Hoi AI noi co DUNG 4 lenh `javis_ask_*`; moi lenh con lai chi o main.json.
    /// Khong lenh nao trong 4 lenh do tra token hay cau hinh (`status` chi tra nhan hien thi cua brain mac dinh va ten agent).
    const ASK_AI_ALLOWED: [&str; 4] = [
        "javis_ask_status",
        "javis_ask_accept_consent",
        "javis_ask_verify_brain",
        "javis_ask_use_brain_anyway",
    ];

    #[test]
    fn thirteen_commands_in_manifest_and_main_json_only_four_in_ask_ai() {
        assert_eq!(JAVIS_ASK_COMMANDS.len(), 13);
        let build = include_str!("../../build.rs");
        let main = include_str!("../../capabilities/main.json");
        let ask_ai = include_str!("../../capabilities/ask-ai.json");
        let others = [
            include_str!("../../capabilities/overlay.json"),
            include_str!("../../capabilities/quick-translate.json"),
            include_str!("../../capabilities/quick-toolbar.json"),
            include_str!("../../capabilities/capture-overlay.json"),
            include_str!("../../capabilities/region-capture.json"),
        ];
        for c in JAVIS_ASK_COMMANDS {
            assert!(
                build.contains(&format!("\"{c}\"")),
                "{c} thieu trong APP_COMMANDS"
            );
            assert!(
                main.contains(&format!("\"{}\"", kebab(c))),
                "{c} thieu trong main.json"
            );
            for o in others {
                assert!(!o.contains(&kebab(c)), "{c} khong duoc cap o cua so phu");
            }
            let quoted = format!("\"{}\"", kebab(c));
            if ASK_AI_ALLOWED.contains(c) {
                assert!(ask_ai.contains(&quoted), "{c} phai duoc cap o ask-ai (D-4)");
            } else {
                assert!(
                    !ask_ai.contains(&quoted),
                    "{c} khong duoc cap o ask-ai (D-4)"
                );
            }
        }
        assert_eq!(
            ask_ai.matches("allow-javis-ask-").count(),
            4,
            "ask-ai.json co dung 4 quyen javis_ask_*"
        );
    }

    #[test]
    fn no_command_returns_the_token_and_source_never_reads_it() {
        for c in JAVIS_ASK_COMMANDS {
            assert!(
                !c.contains("get_token") && !c.contains("reveal") && !c.contains("read_token"),
                "{c}"
            );
        }
        let src = include_str!("javis.rs");
        assert!(
            !src.contains(&["expo", "se()"].concat()),
            "javis.rs khong duoc doc gia tri token"
        );
    }
}
