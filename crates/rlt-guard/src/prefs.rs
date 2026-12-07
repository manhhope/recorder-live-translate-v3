//! Tuy chon tu dung khi im lang (US-QT04): khoang cho phep theo che do, luu rieng cho BYOK va tai khoan.

use serde_json::{json, Value};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Byok,
    Account,
}

/// Danh sach phut cho phep (muc 4 cua spec).
pub const BYOK_OPTIONS: [u32; 9] = [5, 10, 15, 20, 30, 45, 60, 90, 120];
pub const ACCOUNT_OPTIONS: [u32; 5] = [5, 10, 15, 20, 30];
pub const DEFAULT_MIN: u32 = 10;
/// Tran khi che do tai khoan (AC-QT04.6).
pub const ACCOUNT_MAX_MIN: u32 = 30;

pub fn options(mode: Mode) -> &'static [u32] {
    match mode {
        Mode::Byok => &BYOK_OPTIONS,
        Mode::Account => &ACCOUNT_OPTIONS,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum SetError {
    /// Ngoai khoang cho phep, hoac tat o che do tai khoan (AC-QT04.2).
    NotAllowed,
    /// Tat o BYOK ma chua xac nhan (AC-QT04.3).
    ConfirmRequired,
}

impl SetError {
    pub fn code(&self) -> &'static str {
        match self {
            SetError::NotAllowed => "guard_not_allowed",
            SetError::ConfirmRequired => "guard_confirm_required",
        }
    }
}

/// Gia tri da luu. `None` o `byok` nghia la Tat. `account` None nghia la chua chinh rieng.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prefs {
    pub byok: Option<u32>,
    pub account: Option<u32>,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            byok: Some(DEFAULT_MIN),
            account: None,
        }
    }
}

/// Gia tri co hieu luc cho mot che do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Effective {
    /// None = Tat (chi BYOK).
    pub minutes: Option<u32>,
    /// AC-QT04.6: gia tri BYOK da luu vuot gioi han tai khoan nen bi ep ve 30.
    pub clamped: bool,
}

impl Prefs {
    pub fn effective(&self, mode: Mode) -> Effective {
        match mode {
            Mode::Byok => Effective {
                minutes: self.byok,
                clamped: false,
            },
            Mode::Account => {
                if let Some(m) = self.account {
                    if ACCOUNT_OPTIONS.contains(&m) {
                        return Effective {
                            minutes: Some(m),
                            clamped: false,
                        };
                    }
                }
                match self.byok {
                    Some(m) if ACCOUNT_OPTIONS.contains(&m) => Effective {
                        minutes: Some(m),
                        clamped: false,
                    },
                    // Tat hoac ngoai khoang: dung gia tri lon nhat cho phep va bao.
                    _ => Effective {
                        minutes: Some(ACCOUNT_MAX_MIN),
                        clamped: true,
                    },
                }
            }
        }
    }

    /// Dat gia tri. Chi cho phep gia tri trong danh sach cua che do; tat chi o BYOK va can xac nhan.
    pub fn set(
        &mut self,
        mode: Mode,
        minutes: Option<u32>,
        confirm_off: bool,
    ) -> Result<(), SetError> {
        match (mode, minutes) {
            (Mode::Account, None) => Err(SetError::NotAllowed),
            (Mode::Byok, None) => {
                if !confirm_off {
                    return Err(SetError::ConfirmRequired);
                }
                self.byok = None;
                Ok(())
            }
            (m, Some(v)) => {
                if !options(m).contains(&v) {
                    return Err(SetError::NotAllowed);
                }
                match m {
                    Mode::Byok => self.byok = Some(v),
                    Mode::Account => self.account = Some(v),
                }
                Ok(())
            }
        }
    }

    /// JSON luu dia. Khoa nhat quan voi file `guard.json`.
    pub fn to_json(&self) -> Value {
        json!({ "v": 1, "byok_after_min": self.byok, "account_after_min": self.account })
    }

    /// Doc JSON; thieu hoac hong thi dung mac dinh (bat, 10 phut), khong bao gio hieu la "tat".
    pub fn from_json(v: &Value) -> Prefs {
        let d = Prefs::default();
        let byok = match v.get("byok_after_min") {
            Some(Value::Null) => None,
            Some(x) => match x.as_u64() {
                Some(m) if BYOK_OPTIONS.contains(&(m as u32)) => Some(m as u32),
                _ => d.byok,
            },
            None => d.byok,
        };
        let account = v
            .get("account_after_min")
            .and_then(|x| x.as_u64())
            .map(|m| m as u32)
            .filter(|m| ACCOUNT_OPTIONS.contains(m));
        Prefs { byok, account }
    }
}
