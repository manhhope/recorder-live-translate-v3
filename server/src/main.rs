use rlt_account_server::{config::Config, http, Clock, Service};
use std::sync::Arc;
use std::time::Duration;

fn main() {
    let cfg = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("cau hinh sai: {e}");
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
    let sweeper = svc.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(15));
        sweeper.sweep();
    });
    let h = http::serve(svc, &bind, None).expect("bind");
    eprintln!("lang nghe tai {}", h.url());
    loop {
        std::thread::sleep(Duration::from_secs(3600));
    }
}
