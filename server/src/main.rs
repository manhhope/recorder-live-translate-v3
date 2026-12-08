use rlt_account_server::admin::{self, AdminConfig, AdminService};
use rlt_account_server::{config::Config, http, Clock, Service};
use std::sync::Arc;
use std::time::Duration;

fn main() {
    // Dong lenh quan tri chay TRUOC khi doc cau hinh app hay mo CSDL.
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("admin-init-owner") {
        match admin::cli::admin_init_owner(&args[1..]) {
            Ok(m) => println!("{m}"),
            Err(e) => {
                eprintln!("loi: {e}");
                std::process::exit(2);
            }
        }
        return;
    }
    if args.first().map(String::as_str) == Some("service-token") {
        match admin::cli::service_token(&args[1..]) {
            Ok(m) => println!("{m}"),
            Err(e) => {
                eprintln!("loi: {e}");
                std::process::exit(2);
            }
        }
        return;
    }
    let cfg = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("cau hinh sai: {e}");
            std::process::exit(2);
        }
    };
    let admin_cfg = match AdminConfig::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("cau hinh dashboard sai: {e}");
            std::process::exit(2);
        }
    };
    let db_path = std::env::var("RLT_ACCOUNT_DB").ok();
    let conn = rlt_account_server::db::open(db_path.as_deref()).expect("mo CSDL");
    let bind = cfg.bind.clone();
    eprintln!(
        "rlt-account-server (GIA LAP): blocked_v1={} backend={:?} internal_mode={} fake_idp={} google_login={} bind={bind}",
        cfg.blocked_v1,
        cfg.lease_backend,
        cfg.internal_mode(),
        cfg.fake_idp_active(),
        if cfg.google_login_ready() { "san_sang" } else { "TAT (thieu RLT_GOOGLE_CLIENT_SECRET / _FILE)" }
    );
    let svc = Arc::new(Service::new(cfg, Clock::system(), conn));
    // Bang route dashboard sai (thieu quyen, trung, ghi thieu audit) thi server KHONG khoi dong.
    let admin_svc = match admin_cfg {
        Some(c) => match AdminService::new(svc.clone(), c) {
            Ok(a) => Some(a),
            Err(e) => {
                eprintln!("dashboard khong khoi dong duoc: {e}");
                std::process::exit(2);
            }
        },
        None => None,
    };
    let sweeper = svc.clone();
    let admin_sweeper = admin_svc.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(15));
        sweeper.sweep();
        if let Some(a) = &admin_sweeper {
            a.sweep();
        }
    });
    let h = http::serve(svc, &bind, None).expect("bind");
    eprintln!("lang nghe tai {}", h.url());
    // Cong dashboard rieng; loi bind khong lam sap API app.
    let _admin_handle = admin_svc.and_then(|a| {
        eprintln!("{}", a.startup_summary());
        for w in a.cfg.public_warnings() {
            eprintln!("dashboard CANH BAO: {}", w["text"].as_str().unwrap_or(""));
        }
        if let Some(p) = a.list_problem() {
            eprintln!("dashboard: danh sach quan tri chua dung duoc ({p}); moi route admin tra 503");
        }
        let b = a.cfg.bind.clone();
        match http::serve_admin(a, &b, None) {
            Ok(h) => {
                eprintln!("dashboard lang nghe tai {}", h.url());
                Some(h)
            }
            Err(e) => {
                eprintln!("dashboard khong mo duoc cong {b}: {e}");
                None
            }
        }
    });
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}
