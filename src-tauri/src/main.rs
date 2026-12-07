#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// rlt-platform sẽ được nối vào ở M1; khai báo sớm để workspace đúng chiều phụ thuộc.
use rlt_platform as _;

mod account;
mod ai;
mod ask_ai;
mod capture;
mod crashlog;
mod data_upgrade;
mod diag;
mod diskwatch;
mod external;
mod guard;
mod lease_run;
mod meeting;
mod quick;
mod quota;
mod session;
mod shell;
mod subtitle;
mod support;
mod update;

#[tauri::command]
fn core_version() -> String {
    rlt_core::core_version().to_string()
}

/// Bọc handler lệnh: ghi tên lệnh + thời lượng (lệnh đồng bộ chạy trên luồng UI) vào nhật ký chẩn đoán. Không ghi tham số.
fn timed<F>(handler: F) -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static
where
    F: Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static,
{
    move |invoke| {
        let _g = diag::begin_command(invoke.message.command());
        handler(invoke)
    }
}

/// Bo cap phat toan cuc co the dat tran heap. Binh thuong (khong co co `--rlt-docs-helper`) no chi chuyen tiep ve
/// bo cap phat he thong. Che do helper dat tran cung truoc khi doc tep (xem `rlt_docs::helper`).
#[global_allocator]
static ALLOC: rlt_docs::helper::CapAlloc = rlt_docs::helper::CapAlloc;

fn main() {
    // Che do helper chuyen doi tai lieu (ADR-21 R-D2): chay lai chinh app trong tien trinh rieng, TRUOC moi khoi tao khac
    // (khong cua so, khong plugin, khong CSDL). Doc dung mot yeu cau tu stdin roi thoat.
    if std::env::args().nth(1).as_deref() == Some(rlt_docs::helper::HELPER_FLAG) {
        rlt_docs::helper::run_helper_main();
    }
    crashlog::install();
    let app = shell::plugins(tauri::Builder::default())
        .setup(|app| {
            use tauri::Manager;
            let dir = app.path().app_data_dir()?;
            crashlog::set_dir(&dir);
            diag::init(&dir);
            diag::mark("setup_begin");
            let dir_for_shell = dir.clone();
            app.manage(account::AccountApp::new(dir.clone()));
            app.manage(update::UpdateState::default());
            app.manage(update::UpdateSettings(std::sync::Mutex::new(
                rlt_store::Store::open(dir.join("rlt.db"))?,
            )));
            app.manage(subtitle::SubtitleState::load(dir.clone()));
            app.manage(ask_ai::AskAiState::load(dir.clone()));
            app.manage(meeting::MeetingState::load(dir.clone()));
            app.manage(guard::GuardState::load(dir.clone()));
            app.manage(lease_run::LeaseRunState::default());
            std::fs::create_dir_all(&dir)?;
            let store = rlt_store::Store::open(dir.join("rlt.db"))?;
            app.manage(capture::CaptureState {
                store: std::sync::Mutex::new(store),
                data_dir: dir,
            });
            let ai_store = rlt_store::Store::open(dir_for_shell.join("rlt.db"))?;
            let ai_svc = rlt_ai::AiService::new(ai_store, ai::secret_store())
                .with_docs_dir(dir_for_shell.clone())
                .with_doc_helper(rlt_docs::helper::HelperCommand::current_exe()?);
            // tep tam do ghi do dang va .md khong co dong CSDL (ADR-21): don luc khoi dong, loi chi ghi ma
            diag::mark(if ai_svc.sweep_doc_orphans().is_ok() {
                "doc_sweep_ok"
            } else {
                "doc_sweep_failed"
            });
            app.manage(ai::AiState::new(ai_svc));
            let quick_store = rlt_store::Store::open(dir_for_shell.join("rlt.db"))?;
            app.manage(quick::QuickState::new(dir_for_shell.clone(), quick_store));
            let sess_store = std::sync::Arc::new(std::sync::Mutex::new(rlt_store::Store::open(
                dir_for_shell.join("rlt.db"),
            )?));
            // Phien con `recording` o lan mo truoc (app chet giua phien) chan chi muc `uq_sessions_one_recording`:
            // doi thanh `interrupted` TRUOC khi cho ghi phien moi. Khong xoa du lieu; loi chi ghi log, khong chan mo app.
            session::service::recover_stuck_sessions(&sess_store);
            let sess_state = session::SessionState::new(sess_store, dir_for_shell.clone());
            let javis_svc = sess_state.svc.clone();
            // Canh dia day (D7): bo tham do 5 giay khi dang ghi; tam dung phien (khong dung) khi con < 50 MB.
            app.manage(diskwatch::DiskState::new(dir_for_shell.clone()));
            app.manage(quota::QuotaState::new(dir_for_shell.clone()));
            diskwatch::spawn_watcher(app.handle().clone(), javis_svc.clone());
            app.manage(sess_state);
            // Dong bo Javis (ADR-23): thread nen rieng, mac dinh TAT; khong doc khoa khi cong tac tat.
            app.manage(session::javis::start(
                app.handle().clone(),
                dir_for_shell.join("rlt.db"),
                javis_svc,
            )?);
            diag::mark("stores_open");
            shell::setup(app.handle(), dir_for_shell)?;
            diag::mark("shell_setup_done");
            // N-5: bo phat hien chi chay neu nguoi dung da bat (mac dinh tat).
            meeting::start(app.handle());
            // Chong quen tat phien: luong dem 0,5 giay, chi tac dong khi dang ghi.
            guard::start(app.handle());
            // Tao WebView2 thu hai (prewarm quick) va doi monitor tren luong UI ngay trong `setup`, luc vong lap su kien
            // chua chay, la nghi van treo C (chua kiem tren Windows). Tri hoan: sau khi cua so main da len, chay tren luong UI.
            let qa = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(1500)).await;
                diag::mark("quick_setup_begin");
                let qb = qa.clone();
                let _ = qa.run_on_main_thread(move || {
                    quick::setup(&qb);
                    ask_ai::prewarm(&qb);
                    diag::mark("quick_setup_done");
                });
            });
            diag::start_watchdog(app.handle().clone());
            diag::mark("setup_done");
            Ok(())
        })
        .invoke_handler(timed(tauri::generate_handler![
            core_version,
            diag::diag_open_logs,
            diag::diag_js,
            external::open_external,
            data_upgrade::upgrade_report,
            data_upgrade::data_info,
            data_upgrade::data_delete_backups,
            data_upgrade::data_open_folder,
            diskwatch::disk_status,
            quota::quota_get,
            quota::quota_budget_set,
            support::diag_export_logs,
            support::diag_text,
            support::notice_text,
            ai::ai_get_settings,
            ai::ai_save_settings,
            ai::ai_chips_list,
            ai::ai_chip_save,
            ai::ai_chip_add_template,
            ai::ai_chip_delete,
            ai::ai_chip_move,
            ai::ai_chip_reset,
            ai::ai_chips_restore_defaults,
            ai::ai_chip_preview,
            ai::ai_set_api_key,
            ai::ai_clear_api_key,
            ai::ai_accept_consent,
            ai::ai_test_connection,
            ai::ai_list_models,
            ai::ai_list_conversations,
            ai::ai_list_messages,
            ai::ai_ask,
            ai::ai_retry,
            ai::ai_cancel,
            ai::ai_summary_plan,
            ai::ai_summarize,
            ai::minutes::ai_minutes_draft,
            ai::minutes::ai_minutes_translate,
            ai::ai_clear_history,
            ai::ai_delete_conversation,
            ai::ai_login_start,
            ai::ai_login_code,
            ai::ai_login_poll,
            ai::ai_login_cancel,
            ai::ai_login_open,
            ai::ai_cli_status,
            ai::ai_install_info,
            ai::ai_install_start,
            ai::ai_install_poll,
            ai::ai_install_cancel,
            ai::ai_install_open_page,
            ai::ai_help_open_link,
            ai::docs::ai_doc_import,
            ai::docs::ai_doc_list,
            ai::docs::ai_doc_list_attached,
            ai::docs::ai_doc_attach,
            ai::docs::ai_doc_detach,
            ai::docs::ai_doc_delete,
            ai::docs::ai_doc_preview,
            ai::docs::ai_doc_accept_consent,
            ai::docs::ai_doc_revoke_consent,
            ai::docs::ai_doc_stats,
            ai::images::ai_image_add,
            ai::images::ai_image_remove,
            ai::images::ai_image_accept_consent,
            ai::images::ai_image_revoke_consent,
            ai::sessions::ai_ses_list,
            ai::sessions::ai_ses_list_attached,
            ai::sessions::ai_ses_apply,
            ai::sessions::ai_ses_preview,
            ai::sessions::ai_ses_accept_consent,
            ai::sessions::ai_ses_revoke_consent,
            ai::javis::javis_ask_get_config,
            ai::javis::javis_ask_save_config,
            ai::javis::javis_ask_set_token,
            ai::javis::javis_ask_clear_token,
            ai::javis::javis_ask_brain_save,
            ai::javis::javis_ask_brain_remove,
            ai::javis::javis_ask_brain_set_default,
            ai::javis::javis_ask_test_connection,
            ai::javis::javis_ask_status,
            ai::javis::javis_ask_accept_consent,
            ai::javis::javis_ask_revoke_consent,
            ai::javis::javis_ask_verify_brain,
            ai::javis::javis_ask_use_brain_anyway,
            shell::settings_pane::open_system_settings,
            quick::quick_translate,
            quick::quick_cancel,
            quick::quick_history,
            quick::quick_clear_history,
            quick::quick_hide,
            quick::quick_ax_status,
            quick::quick_prefs_get,
            quick::quick_prefs_set,
            quick::quick_inline_run,
            quick::quick_ocr_translate,
            quick::deepl::deepl_save_key,
            quick::deepl::deepl_has_key,
            quick::deepl::deepl_clear_key,
            quick::deepl::deepl_test_connection,
            meeting::meeting_get,
            meeting::meeting_set_enabled,
            meeting::meeting_dismiss_invite,
            meeting::meeting_note_recording_success,
            meeting::meeting_set_app_muted,
            meeting::meeting_respond,
            meeting::meeting_clear_data,
            meeting::meeting_reset_silent,
            meeting::meeting_request_permission,
            guard::guard_get,
            guard::guard_set_after,
            guard::guard_answer,
            guard::guard_dismiss_end,
            shell::shell_set_recording,
            shell::shell_set_keep_awake,
            shell::shell_set_locale,
            shell::shortcuts_status,
            shell::shortcuts_list,
            shell::shortcut_reset,
            shell::shortcut_rebind,
            shell::shortcut_set_enabled,
            shell::shell_show_main,
            shell::shortcut_clear,
            shell::shortcut_reset_all,
            shell::shortcut_suspend,
            shell::shortcut_resume,
            ask_ai::ask_ai_toggle,
            ask_ai::ask_ai_open,
            ask_ai::ask_ai_hide,
            ask_ai::ask_ai_open_settings,
            ask_ai::ask_target,
            ask_ai::ask_target_set,
            ask_ai::ask_ai_prefs_get,
            ask_ai::ask_ai_prefs_set,
            ask_ai::ask_ai_reset_position,
            shell::autostart_get,
            shell::autostart_set,
            shell::quit_app,
            shell::restart_app,
            update::update_check,
            update::update_download,
            update::update_install,
            update::update_auto_get,
            update::update_auto_set,
            subtitle::subtitle_open,
            subtitle::subtitle_close,
            subtitle::subtitle_get,
            subtitle::subtitle_lines,
            subtitle::subtitle_font_step,
            subtitle::subtitle_set_mode,
            subtitle::subtitle_set_opacity,
            subtitle::subtitle_reset_colors,
            subtitle::subtitle_set_color,
            subtitle::subtitle_set_hidden,
            subtitle::subtitle_reset_position,
            subtitle::subtitle_set_locked,
            subtitle::subtitle_set_click_through,
            capture::capture_begin,
            capture::capture_cancel,
            capture::capture_commit,
            capture::session_captures,
            session::session_start,
            session::session_pause,
            session::session_resume,
            session::session_set_source,
            session::session_stop,
            session::session_new,
            session::session_state,
            session::session_lines,
            session::consent_get,
            session::consent_accept,
            session::soniox_save_api_key,
            session::soniox_has_api_key,
            session::soniox_clear_api_key,
            session::soniox_test_connection,
            session::soniox_diag_realtime,
            session::permissions_status,
            session::screen_permission_check,
            session::record_prefs_get,
            session::segment_prefs_get,
            session::segment_prefs_set,
            session::record_prefs_set,
            session::speaker_rename,
            session::speakers_list,
            session::speaker_following_lines,
            session::speaker_fix_lines,
            session::speaker_fix_undo,
            session::speaker_create,
            session::speaker_merge,
            session::speaker_unmerge,
            session::speaker_merge_decline,
            session::speaker_merge_suggestions,
            session::speaker_counters_get,
            session::speaker_notice_get,
            session::speaker_notice_seen,
            session::sessions_list,
            session::session_get,
            session::session_rename,
            session::session_delete,
            session::records_search,
            session::session_export,
            capture::session_capture_attach,
            session::highlight_toggle,
            session::glossary_list,
            session::glossary_add,
            session::glossary_delete,
            session::glossary_import_csv,
            session::glossary_terms,
            session::glossary_add_in,
            session::glossary_edit,
            session::glossary_promote,
            session::glossary_projects,
            session::glossary_project_create,
            session::glossary_project_update,
            session::glossary_project_flags,
            session::glossary_project_impact,
            session::glossary_project_delete,
            session::glossary_preview,
            session::glossary_import_csv_in,
            session::glossary_export_csv,
            session::glossary_check,
            session::glossary_check_lines,
            session::session_set_project,
            session::session_get_project,
            session::minutes_get,
            session::minutes_langs,
            session::minutes_sessions,
            session::minutes_blank,
            session::minutes_save,
            session::minutes_restore_ai,
            session::minutes_restore_prev,
            session::minutes_delete,
            session::minutes_sources,
            session::minutes_preview,
            session::minutes_export,
            session::usage_week,
            session::usage_export_csv,
            session::usage_clear,
            session::usage_week_source,
            session::usage_week_cached,
            session::usage_export_week_csv,
            session::drive_status,
            session::drive_sync,
            session::drive_connection_status,
            session::drive_save_client_config,
            session::drive_connect,
            session::drive_disconnect,
            session::drive_connect_cancel,
            session::drive_sync_now,
            account::account_status,
            account::account_refresh,
            account::account_sign_in,
            account::account_sign_in_cancel,
            account::account_sign_in_reopen,
            account::account_open_google_permissions,
            account::account_resume_login,
            account::account_sign_out,
            account::account_delete,
            session::javis::javis_get_config,
            session::javis::javis_save_config,
            session::javis::javis_action,
            session::mic_permission_request,
            session::import_dotnet_pick
        ]))
        .build(tauri::generate_context!())
        .expect("error while building tauri application");
    // Nang cap CSDL co sao luu (D5): sau `build` (da co duong dan, plugin single-instance da loai ban chay thu hai) va TRUOC
    // `run` (chua co cua so/vong lap su kien, nen hop thoai goc chay dong bo duoc), tuc la truoc moi `Store::open`.
    let data_dir = {
        use tauri::Manager;
        app.path()
            .app_data_dir()
            .expect("khong xac dinh duoc thu muc du lieu")
    };
    let _ = std::fs::create_dir_all(&data_dir);
    crashlog::set_dir(&data_dir);
    diag::init(&data_dir);
    let gate = data_upgrade::run_gate(&data_dir, &data_upgrade::NativePrompt);
    if gate.exit {
        diag::log("upgrade", "exit after upgrade gate");
        return;
    }
    {
        use tauri::Manager;
        app.manage(data_upgrade::UpgradeState::new(data_dir, gate.report));
    }
    app.run(|app, event| {
        crashlog::guard("run_event", || shell::on_run_event(app, &event));
    });
}
