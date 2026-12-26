slint::include_modules!();

use supra_i18n::{text, Language};
use std::rc::Rc;

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;
    let language = Rc::new(std::cell::Cell::new(Language::English));
    let count = if let Some(paths) = directories::ProjectDirs::from("com", "Supra", "SupraHR") {
        supra_db::open(&paths.data_local_dir().join("supra-hr.sqlite3"))
            .and_then(|db| supra_db::active_employee_count(&db))
            .unwrap_or(0)
    } else { 0 };
    app.set_employee_count(count.to_string().into());
    update_ui(&app, Language::English);
    let weak = app.as_weak();
    let lang = language.clone();
    app.on_toggle_language(move || {
        let next = lang.get().toggle();
        lang.set(next);
        if let Some(app) = weak.upgrade() { update_ui(&app, next); }
    });
    app.run()
}

fn update_ui(app: &MainWindow, language: Language) {
    app.set_is_rtl(language.is_rtl());
    app.set_app_title(text(language, "app_name").into());
    app.set_welcome(text(language, "welcome").into());
    app.set_dashboard_label(text(language, "dashboard").into());
    app.set_employees_label(text(language, "employees").into());
    app.set_attendance_label(text(language, "attendance").into());
    app.set_leave_label(text(language, "leave").into());
    app.set_payroll_label(text(language, "payroll").into());
    app.set_reports_label(text(language, "reports").into());
    app.set_settings_label(text(language, "settings").into());
    app.set_active_employees_label(text(language, "active_employees").into());
    app.set_attendance_today_label(text(language, "attendance_today").into());
    app.set_pending_leave_label(text(language, "pending_leave").into());
    app.set_payroll_month_label(text(language, "payroll_month").into());
    app.set_quick_actions_label(text(language, "quick_actions").into());
    app.set_add_employee_label(text(language, "add_employee").into());
    app.set_record_attendance_label(text(language, "record_attendance").into());
    app.set_new_payroll_label(text(language, "new_payroll").into());
    app.set_recent_activity_label(text(language, "recent_activity").into());
    app.set_ready_message(text(language, "ready_message").into());
}
